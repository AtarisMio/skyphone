import type { AppError, LocaleBundle } from "./types";

export type I18nParams = Record<string, string | number>;

export function pluralCategory(locale: string, count: number): string {
  const n = Math.abs(Math.trunc(count));
  switch (locale) {
    case "zh":
    case "ja":
    case "ko":
      return "other";
    case "ru": {
      const mod10 = n % 10;
      const mod100 = n % 100;
      if (mod10 === 1 && mod100 !== 11) return "one";
      if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return "few";
      if (mod10 === 0 || (mod10 >= 5 && mod10 <= 9) || (mod100 >= 11 && mod100 <= 14)) return "many";
      return "other";
    }
    case "fr":
      return n === 0 || n === 1 ? "one" : "other";
    default:
      return n === 1 ? "one" : "other";
  }
}

export function interpolate(template: string, params?: I18nParams): string {
  if (!params || !template.includes("{")) return template;
  return template.replace(/\{([\w-]+)\}/g, (match, name: string) =>
    params[name] !== undefined ? String(params[name]) : match,
  );
}

export function translate(bundle: LocaleBundle, key: string, params?: I18nParams): string {
  const messages = bundle.messages;
  if (params && typeof params.count === "number") {
    const cat = pluralCategory(bundle.locale, params.count);
    const pluralKey = `${key}.${cat}`;
    if (messages[pluralKey] !== undefined) return interpolate(messages[pluralKey], params);
    const otherKey = `${key}.other`;
    if (messages[otherKey] !== undefined) return interpolate(messages[otherKey], params);
  }
  const value = messages[key];
  return value !== undefined ? interpolate(value, params) : key;
}

export function localizeError(err: unknown, bundle: LocaleBundle): string {
  if (!err) return translate(bundle, "errors.generic.body");
  if (typeof err === "object" && "code" in err) {
    const appErr = err as AppError;
    const bodyKey = `errors.${appErr.code}.body`;
    const body = translate(bundle, bodyKey, appErr.params);
    if (body !== bodyKey) return body;
    const directKey = `errors.${appErr.code}`;
    const direct = translate(bundle, directKey, appErr.params);
    if (appErr.detail && (appErr.code === "apk_install_failed" || appErr.code === "preview_tap_failed")) {
      return `${direct} · ${appErr.detail}`;
    }
    if (direct !== directKey) return direct;
    if (appErr.detail) return appErr.detail;
    return translate(bundle, "errors.generic.body");
  }
  return String(err);
}
