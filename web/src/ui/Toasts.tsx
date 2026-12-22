import { useCallback, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Icon } from "./Icons";

export type ToastKind = "error" | "success" | "info";
export type Toast = { id: number; kind: ToastKind; text: string };

export function useToasts() {
  const [toasts, setToasts] = useState<Toast[]>([]);
  const next = useRef(1);
  const timers = useRef(new Map<number, ReturnType<typeof setTimeout>>());

  const dismiss = useCallback((id: number) => {
    const timer = timers.current.get(id);
    if (timer) { clearTimeout(timer); timers.current.delete(id); }
    setToasts(list => list.filter(t => t.id !== id));
  }, []);

  const push = useCallback((kind: ToastKind, text: string, ms?: number) => {
    if (!text) return;
    const id = next.current++;
    setToasts(list => [...list.slice(-3), { id, kind, text }]);
    const delay = ms ?? (kind === "error" ? 9000 : 3600);
    if (delay > 0) timers.current.set(id, setTimeout(() => dismiss(id), delay));
    return id;
  }, [dismiss]);

  useEffect(() => () => {
    for (const timer of timers.current.values()) clearTimeout(timer);
  }, []);

  return { toasts, push, dismiss };
}

export function ToastStack({ toasts, onDismiss }: { toasts: Toast[]; onDismiss: (id: number) => void }) {
  if (!toasts.length) return null;
  return createPortal(
    <div className="ui-toasts" aria-live="polite">
      {toasts.map(toast => (
        <div className={`ui-toast ui-toast--${toast.kind}`} key={toast.id} role={toast.kind === "error" ? "alert" : "status"}>
          <Icon name={toast.kind === "error" ? "alert" : toast.kind === "success" ? "check" : "info"} small />
          <span className="ui-toast__text">{toast.text}</span>
          <button className="icon-btn" aria-label="Dismiss notification" onClick={() => onDismiss(toast.id)}>
            <Icon name="close" small />
          </button>
        </div>
      ))}
    </div>, document.body);
}
