// Runs once on the phone after password delivery. No field text, hierarchy,
// screenshot, credential, or device identifier crosses this protocol.
package skyphone;

import android.app.UiAutomation;
import android.os.HandlerThread;
import android.os.Looper;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;

public final class ReleaseFocus {
    private static boolean eligible(AccessibilityNodeInfo field, String app) {
        return field.isFocused() && field.isVisibleToUser() && field.isEnabled()
                && field.isPassword() && field.isEditable()
                && app.equals(field.getPackageName());
    }

    private static void run(UiAutomation ui, String app) throws Exception {
        // The connection can be ready just before its first focused window.
        long end = SystemClock.uptimeMillis() + 600;
        AccessibilityNodeInfo field;
        while ((field = ui.findFocus(AccessibilityNodeInfo.FOCUS_INPUT)) == null) {
            if (SystemClock.uptimeMillis() >= end) return;
            SystemClock.sleep(30);
        }
        if (!eligible(field, app)) return;
        // The Mac rechecks the original USB transport, user, window and editor
        // sequence. Disconnect, cancellation or a different field means no action.
        System.out.write('R');
        System.out.flush();
        if (System.in.read() != 'Y' || !field.refresh() || !eligible(field, app)
                || !field.equals(ui.findFocus(AccessibilityNodeInfo.FOCUS_INPUT))) return;
        if (field.performAction(AccessibilityNodeInfo.ACTION_CLEAR_FOCUS)
                && field.refresh() && !field.isFocused()) {
            System.out.write('C');
            System.out.flush();
        }
    }

    public static void main(String[] args) throws Exception {
        HandlerThread thread = new HandlerThread("SkyphoneFocus");
        thread.start();
        try {
            // Standalone shell entry point, with no installed service or changes
            // to the user's accessibility settings.
            Class<?> binder = Class.forName("android.app.IUiAutomationConnection");
            Object connection = Class.forName("android.app.UiAutomationConnection")
                    .getConstructor().newInstance();
            UiAutomation ui = UiAutomation.class.getConstructor(Looper.class, binder)
                    .newInstance(thread.getLooper(), connection);
            UiAutomation.class.getMethod("connect", int.class).invoke(ui,
                    UiAutomation.FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES);
            try {
                run(ui, args[0]);
            } finally {
                UiAutomation.class.getMethod("disconnect").invoke(ui);
            }
        } finally {
            thread.quitSafely();
        }
    }
}
