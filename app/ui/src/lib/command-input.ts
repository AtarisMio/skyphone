import type { KeyboardEvent } from "react";

export function handleCommandEnter(event: KeyboardEvent, submit: () => void) {
  if (event.key !== "Enter" || event.shiftKey) return;

  // WebKit can dispatch compositionend before the Enter that committed the
  // text. That keydown still carries the IME code even when isComposing is false.
  const { isComposing, keyCode } = event.nativeEvent;
  if (isComposing || keyCode === 229) return;

  event.preventDefault();
  // Holding the commit key can produce ordinary Enter repeats after the IME closes.
  if (!event.repeat) submit();
}
