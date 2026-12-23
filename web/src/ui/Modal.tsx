import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { Icon, type IconName } from "./Icons";

export function Modal({ open, onClose, title, subtitle, icon, size = "md", children, footer }: {
  open: boolean; onClose: () => void; title: string; subtitle?: string;
  icon?: IconName; size?: "sm" | "md" | "lg"; children: ReactNode; footer?: ReactNode;
}) {
  const titleId = useId();
  const panel = useRef<HTMLDivElement>(null);
  const [mounted, setMounted] = useState(open);
  const [closing, setClosing] = useState(false);

  useEffect(() => {
    if (open) { setMounted(true); setClosing(false); }
    else if (mounted) {
      setClosing(true);
      const timer = setTimeout(() => { setMounted(false); setClosing(false); }, 160);
      return () => clearTimeout(timer);
    }
  }, [open, mounted]);

  useEffect(() => {
    if (!open || !mounted) return;
    const previous = document.activeElement as HTMLElement | null;
    const root = panel.current;
    const focusable = () => root ? [...root.querySelectorAll<HTMLElement>(
      'button:not(:disabled), select:not(:disabled), input:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])')] : [];
    (focusable()[0] ?? root)?.focus();

    function onKey(event: KeyboardEvent) {
      if (event.key === "Escape") { event.preventDefault(); onClose(); return; }
      if (event.key !== "Tab") return;
      const items = focusable();
      if (!items.length) { event.preventDefault(); return; }
      const first = items[0], last = items[items.length - 1];
      if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    }
    document.addEventListener("keydown", onKey);
    return () => { document.removeEventListener("keydown", onKey); previous?.focus?.(); };
  }, [open, mounted, onClose]);

  if (!mounted) return null;
  return createPortal(
    <div className={`ui-modal-backdrop${closing ? " is-closing" : ""}`} onMouseDown={e => {
      if (e.target === e.currentTarget) onClose();
    }}>
      <div ref={panel} role="dialog" aria-modal="true" aria-labelledby={titleId}
        className={`ui-modal ui-modal--${size}${closing ? " is-closing" : ""}`} tabIndex={-1}>
        <div className="ui-modal__head">
          <div className="ui-modal__title">
            {icon && <span className="ui-modal__icon"><Icon name={icon} small /></span>}
            <div>
              <h2 id={titleId}>{title}</h2>
              {subtitle && <p>{subtitle}</p>}
            </div>
          </div>
          <button className="icon-btn" aria-label="Close dialog" onClick={onClose}>
            <Icon name="close" small />
          </button>
        </div>
        <div className="ui-modal__body">{children}</div>
        {footer && <div className="ui-modal__foot">{footer}</div>}
      </div>
    </div>, document.body);
}

export type MenuItem =
  | { kind: "item"; label: string; icon?: IconName; shortcut?: string; onSelect: () => void; disabled?: boolean }
  | { kind: "separator" }
  | { kind: "heading"; label: string };

export function MenuBar({ menus }: { menus: { label: string; items: MenuItem[] }[] }) {
  const [openMenu, setOpenMenu] = useState<string | null>(null);
  const bar = useRef<HTMLDivElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  useEffect(() => {
    setQuery("");
    if (openMenu === "Add") search.current?.focus();
  }, [openMenu]);
  const hasAddMenu = menus.some(menu => menu.label === "Add");
  useEffect(() => {
    if (!hasAddMenu) return;
    const onAdd = (event: KeyboardEvent) => {
      const target = event.target;
      if (event.defaultPrevented || !event.shiftKey || event.ctrlKey || event.metaKey || event.altKey ||
          event.key.toLowerCase() !== "a" ||
          (target instanceof HTMLElement && (target.isContentEditable || !!target.closest("input, textarea, select, [role='dialog']")))) return;
      event.preventDefault();
      setOpenMenu(menu => menu === "Add" ? null : "Add");
    };
    document.addEventListener("keydown", onAdd);
    return () => document.removeEventListener("keydown", onAdd);
  }, [hasAddMenu]);

  useEffect(() => {
    if (!openMenu) return;
    const onDown = (e: MouseEvent) => {
      if (!bar.current?.contains(e.target as Node)) setOpenMenu(null);
    };
    const onKey = (e: KeyboardEvent) => { if (e.key === "Escape") setOpenMenu(null); };
    document.addEventListener("mousedown", onDown);
    document.addEventListener("keydown", onKey);
    return () => { document.removeEventListener("mousedown", onDown); document.removeEventListener("keydown", onKey); };
  }, [openMenu]);

  return (
    <div className="ui-menubar" ref={bar} role="menubar">
      {menus.map(menu => (
        <div className="ui-menu" key={menu.label}>
          <button role="menuitem" aria-haspopup="menu" aria-expanded={openMenu === menu.label}
            className={`ui-menu__trigger${openMenu === menu.label ? " is-open" : ""}`}
            onClick={() => setOpenMenu(v => v === menu.label ? null : menu.label)}
            onMouseEnter={() => openMenu && setOpenMenu(menu.label)}>
            {menu.label}
          </button>
          {openMenu === menu.label && (
            <div className={`ui-menu__popover${menu.label === "Add" ? " ui-menu__popover--add" : ""}`} role="menu" aria-label={menu.label}>
              {menu.label === "Add" && <input ref={search} aria-label="Search Add menu" placeholder="Search Add menu…" value={query}
                onChange={e => setQuery(e.currentTarget.value)} onKeyDown={e => {
                  if (e.key === "Enter") { e.preventDefault(); e.currentTarget.parentElement?.querySelector<HTMLButtonElement>("button:not(:disabled)")?.click(); }
                  if (e.key === "ArrowDown") { e.preventDefault(); e.currentTarget.parentElement?.querySelector<HTMLButtonElement>("button:not(:disabled)")?.focus(); }
                }} />}
              {menu.items.filter(item => menu.label !== "Add" || !query.trim() ||
                item.kind === "item" && item.label.toLowerCase().includes(query.trim().toLowerCase())).map((item, i) => item.kind === "separator"
                ? <div className="ui-menu__sep" key={i} role="separator" />
                : item.kind === "heading" ? <div className="ui-menu__heading" key={item.label}>{item.label}</div>
                : <button role="menuitem" key={item.label} disabled={item.disabled}
                    onClick={() => { setOpenMenu(null); item.onSelect(); }}>
                    {item.icon && <Icon name={item.icon} small />}
                    <span className="ui-menu__label">{item.label}</span>
                    {item.shortcut && <span className="ui-key">{item.shortcut}</span>}
                  </button>)}
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
