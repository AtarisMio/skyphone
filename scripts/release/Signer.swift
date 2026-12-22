// Compile once outside the checkout. Only these fixed tools receive the secret via stdin.
import Foundation
import Security

umask(0o077)
let root = FileManager.default.homeDirectoryForCurrentUser
    .appendingPathComponent("Library/Application Support/Skyphone/Signing")
let primary = root.appendingPathComponent("release.p12").path
let backup = root.deletingLastPathComponent().appendingPathComponent("Backup/release.p12").path
let java = "/opt/homebrew/opt/openjdk@21/libexec/openjdk.jdk/Contents/Home"
let signer = NSHomeDirectory() + "/Library/Android/sdk/build-tools/36.0.0/apksigner"
let alias = "skyphone-release"
let query: [String: Any] = [
    kSecClass as String: kSecClassGenericPassword,
    kSecAttrService as String: "dev.skyphone.android.release",
    kSecAttrAccount as String: alias,
    kSecAttrSynchronizable as String: false
]
func require(_ ok: Bool, _ message: String) {
    if !ok { fputs(message + "\n", stderr); exit(1) }
}
let args = CommandLine.arguments
require(args.count >= 2, "Use create, certificate, sign or restore-test")
let create = args[1] == "create"
if create {
    for path in [primary, backup] {
        require(!FileManager.default.fileExists(atPath: path), "Existing keystore")
    }
    var random = [UInt8](repeating: 0, count: 48)
    require(SecRandomCopyBytes(kSecRandomDefault, random.count, &random) == errSecSuccess, "Random source unavailable")
    var item = query
    item[kSecValueData as String] = Data(random).base64EncodedData()
    let status = SecItemAdd(item as CFDictionary, nil)
    require(status == errSecSuccess, "Cannot add Keychain item (\(status)). Never overwrite.")
}
var lookup = query
lookup[kSecReturnData as String] = true
var result: CFTypeRef?
let status = SecItemCopyMatching(lookup as CFDictionary, &result)
require(status == errSecSuccess, "Cannot access Keychain (\(status))")
guard let password = result as? Data else { exit(1) }

func run(_ tool: String, _ arguments: [String]) throws {
    let proc = Process()
    proc.executableURL = URL(fileURLWithPath: tool)
    proc.arguments = arguments
    proc.environment = ["JAVA_HOME": java, "PATH": java + "/bin:/usr/bin:/bin"]
    let input = Pipe()
    proc.standardInput = input
    try proc.run()
    for _ in 0..<2 {
        input.fileHandleForWriting.write(password)
        input.fileHandleForWriting.write(Data([10]))
    }
    input.fileHandleForWriting.closeFile()
    proc.waitUntilExit()
    require(proc.terminationStatus == 0, "Tool failed. Preserve the keystore and Keychain item.")
}

switch args[1] {
case "create":
    try run(java + "/bin/keytool", ["-genkeypair", "-storetype", "PKCS12",
        "-keystore", primary, "-alias", alias, "-keyalg", "RSA", "-keysize", "4096",
        "-validity", "14610", "-dname", "CN=Skyphone Android Release"])
    try FileManager.default.copyItem(atPath: primary, toPath: backup)
case "certificate":
    try run(java + "/bin/keytool", ["-list", "-v", "-keystore", primary, "-alias", alias])
case "sign", "restore-test":
    require(args.count == 4 && args[2].hasSuffix(".apk") && args[3].hasSuffix(".apk")
        && !FileManager.default.fileExists(atPath: args[3]), "Expected input and new output APK paths")
    try run(signer, ["sign", "--ks", args[1] == "sign" ? primary : backup,
        "--ks-key-alias", alias, "--v4-signing-enabled", "false", "--out", args[3], args[2]])
default: exit(2)
}
