import { ChevronDown, ChevronUp } from "lucide-react";
import {
  Children,
  isValidElement,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type InputHTMLAttributes,
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";
import { cx } from "../../../lib/cx";
import { isMac } from "../../../lib/keys";
import s from "./Input.module.css";

export interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  /** 14px leading icon. */
  icon?: ReactNode;
  invalid?: boolean;
  /** Applied to the outer control (width/height overrides). */
  className?: string;
}

export function Input({ icon, invalid, className, ...rest }: InputProps) {
  return (
    <label className={cx(s.input, invalid && s.invalid, className)}>
      {icon && <span className={s.icon}>{icon}</span>}
      <input className={s.field} aria-invalid={invalid || undefined} {...rest} />
    </label>
  );
}

export interface SelectProps {
  value: string;
  /** Shaped like a native `change` event so call sites read `e.target.value`. */
  onChange: (e: { target: { value: string } }) => void;
  /** `<option value="…">label</option>` children (falsy ones are skipped). */
  children: ReactNode;
  disabled?: boolean;
  autoFocus?: boolean;
  "aria-label"?: string;
  /** Applied to the outer control (width overrides). */
  className?: string;
}

interface Opt {
  value: string;
  label: ReactNode;
  /** Shown greyed and not pickable; `title` says why. */
  disabled?: boolean;
  title?: string;
}

type OptionElement = ReactElement<{ value?: string | number; children?: ReactNode; disabled?: boolean; title?: string }>;

/** `<option>` children → the rows the list renders. */
function options(children: ReactNode): Opt[] {
  return Children.toArray(children)
    .filter((c): c is OptionElement => isValidElement(c))
    .map((c) => ({ value: String(c.props.value ?? ""), label: c.props.children, disabled: c.props.disabled, title: c.props.title }));
}

/** The text of a `ReactNode` label: its string and number bits, in order. */
function textOf(n: ReactNode): string {
  if (typeof n === "string" || typeof n === "number") return String(n);
  if (Array.isArray(n)) return n.map(textOf).join("");
  if (isValidElement<{ children?: ReactNode }>(n)) return textOf(n.props.children);
  return "";
}

/** Viewport rect for the list: under the field, flipped above it when the bottom edge is close. */
function useDropPosition(open: boolean, anchor: RefObject<HTMLElement | null>, list: RefObject<HTMLElement | null>) {
  const [pos, setPos] = useState<{ left: number; top: number; width: number } | null>(null);
  useLayoutEffect(() => {
    if (!open) {
      setPos(null);
      return;
    }
    const a = anchor.current;
    const l = list.current;
    if (!a || !l) return;
    const r = a.getBoundingClientRect();
    const h = l.getBoundingClientRect().height;
    const pad = 4;
    const below = r.bottom + pad;
    setPos({
      left: Math.max(pad, Math.min(r.left, window.innerWidth - r.width - pad)),
      top: below + h > window.innerHeight - pad ? Math.max(pad, r.top - pad - h) : below,
      width: r.width,
    });
  }, [open, anchor, list]);
  return pos;
}

// A wheel event closer than this to the one before continues the same scroll. Chosen for margin: on a Mac trackpad the
// events of one scroll were measured up to 67 ms apart, and in one case more than 71 ms apart across a key typed during
// it.
const WHEEL_RUN_GAP = 200;

/**
 * Select (style guide `Select`): input anatomy + chevron, list drawn by the app. A native `<select>`
 * popup is an OS window that ignores the page theme — light-on-dark inside the dark app on Windows.
 *
 * Focus stays on the trigger while the list is open (`aria-activedescendant`), so the surrounding
 * dialog's focus trap and Tab order are unaffected.
 */
export function Select({ value, onChange, children, disabled, autoFocus, className, "aria-label": label }: SelectProps) {
  const opts = options(children);
  const selected = opts.findIndex((o) => o.value === value);
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const btn = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const id = useId();
  const pos = useDropPosition(open, btn, list);
  const typed = useRef({ text: "", at: 0 });
  // The last pointer position an option saw since the list opened, and whether a key holds the highlight: in this
  // opening one moved it, or typed the list open onto a match, and no real move or wheel that starts a scroll has come
  // since. `wheelAt` is the time of the last wheel event over the list, and `settle` the timer that scrolls the active
  // option back into view once a scroll that went on under the hold has stopped. See the options' onMouseMove and the
  // listbox's onWheel.
  const pointer = useRef<{ x: number; y: number } | null>(null);
  const keyed = useRef(false);
  const wheelAt = useRef(-Infinity);
  const settle = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  // The list is placed once, from the field's rect: close it rather than let it drift.
  useEffect(() => {
    if (!open) return;
    const close = (e?: Event) => {
      if (e?.target instanceof Node && list.current?.contains(e.target)) return;
      setOpen(false);
    };
    window.addEventListener("resize", close);
    document.addEventListener("scroll", close, true);
    return () => {
      window.removeEventListener("resize", close);
      document.removeEventListener("scroll", close, true);
    };
  }, [open]);

  useEffect(() => {
    if (open) list.current?.children[active]?.scrollIntoView?.({ block: "nearest" });
  }, [open, active]);

  /**
   * `i` if it can be picked, else the nearest option that can: past it in direction `d` first, then
   * back the other way (`i` only when no option can be picked at all). A dialog that appends the ref
   * it was opened for once that ref is gone puts a disabled option last *and* selects it — searching
   * only downwards from there finds nothing and leaves the active option on a dead row.
   */
  function pickable(i: number, d: number) {
    for (let j = i; j >= 0 && j < opts.length; j += d) if (!opts[j].disabled) return j;
    for (let j = i; j >= 0 && j < opts.length; j -= d) if (!opts[j].disabled) return j;
    return i;
  }

  function show() {
    pointer.current = null;
    keyed.current = false;
    setActive(pickable(Math.max(0, selected), 1));
    setOpen(true);
  }

  function pick(i: number) {
    const o = opts[i];
    if (o?.disabled) return;
    typed.current.text = "";
    setOpen(false);
    if (o && o.value !== value) onChange({ target: { value: o.value } });
  }

  // The active option is always one that can be picked: a disabled one would swallow Enter (and the
  // Alt+↑ that commits it) without even closing the list.
  function move(d: number) {
    keyed.current = true;
    setActive((i) => {
      const next = pickable(Math.min(opts.length - 1, Math.max(0, i + d)), d);
      return opts[next]?.disabled ? i : next;
    });
  }

  /**
   * The option the typed buffer `q` names, or -1: the first option the whole buffer starts, then —
   * for one letter over and over (`f`, `ff`, `fff`) — the next option starting with it, from the
   * active one on, then the first option the buffer appears in. The whole buffer goes first so a
   * doubled start (`11.0.0` next to `1.1.0`) can be reached. Disabled options are never a match.
   */
  function search(q: string) {
    const texts = opts.map((o) => (textOf(o.label) || o.value).toLowerCase());
    const hit = (from: number, ok: (t: string) => boolean) => {
      for (let n = 1; n <= opts.length; n++) {
        const i = (from + n) % opts.length;
        if (!opts[i].disabled && ok(texts[i])) return i;
      }
      return -1;
    };
    const top = opts.length - 1; // …so the walk starts at 0.
    if (q.length > 1) {
      const starts = hit(top, (t) => t.startsWith(q));
      if (starts >= 0) return starts;
    }
    if ([...q].every((c) => c === q[0])) {
      // Shut, `active` is wherever the last visit left it: the walk starts after the selected
      // option — from the top when none is (-1).
      const cycled = hit(open ? active : selected, (t) => t.startsWith(q[0]));
      if (cycled >= 0) return cycled;
    }
    return hit(top, (t) => t.includes(q));
  }

  function onKeyDown(e: KeyboardEvent<HTMLButtonElement>) {
    // Alt+↓ opens the list and Alt+↑ takes the active option with it (a native select and the ARIA
    // combobox pattern both commit on that chord); every other Alt chord belongs to whatever holds
    // the combobox (the interactive rebase claims Alt+↑/↓ in the capture phase, before this runs).
    // A chord we act on stops here, like Escape below: an ancestor must not act on it as well.
    // AltGr arrives as Ctrl+Alt on Windows (on Linux it is Level3, and the character usually comes with
    // neither), and macOS's Option as Alt alone: a character typed with either is type-ahead, not a
    // chord. Except Option+digit, which stays the view switch (`useShortcuts`): type-ahead would
    // prevent it.
    const altChar = e.altKey && e.key.length === 1 && (e.ctrlKey || (isMac() && !/^Digit/.test(e.code)));
    if (e.altKey && !altChar) {
      if (e.key === "ArrowDown" && !open) {
        e.preventDefault();
        e.stopPropagation();
        show();
      } else if (e.key === "ArrowUp" && open) {
        e.preventDefault();
        e.stopPropagation();
        pick(active);
      }
      return;
    }
    // Type-ahead, like a native select: printable keys build a buffer (a gap over half a second
    // starts a new one) and the match becomes the active option — opening the list on it when it is
    // shut, but never committing. `show()` would put the active option back on the selected one.
    // Space is text while a buffer is live (`always c…`): picking with it there would commit whatever
    // the letters before it had reached. With no buffer it keeps its open/pick meaning below.
    const now = Date.now();
    // `abs`: a clock set back must not keep a stale buffer alive for good.
    const live = Math.abs(now - typed.current.at) <= 500 ? typed.current.text : "";
    if (e.key.length === 1 && (e.key !== " " || live) && (!e.ctrlKey || altChar) && !e.metaKey && !e.nativeEvent.isComposing) {
      e.preventDefault();
      const text = live + e.key.toLowerCase();
      typed.current = { text, at: now };
      const match = search(text);
      if (match >= 0) {
        if (!open) pointer.current = null;
        keyed.current = true;
        setActive(match);
        setOpen(true);
      }
      return;
    }
    // Any other key ends the word being typed: `m`, Enter, `f` is `f`, not `mf`.
    typed.current.text = "";
    if (!open) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        show();
      }
      return;
    }
    if (e.key === "Escape") {
      // The list owns Escape while it is open; the dialog behind it must not close too.
      e.preventDefault();
      e.stopPropagation();
      setOpen(false);
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      pick(active);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      move(1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      move(-1);
    } else if (e.key === "Home") {
      e.preventDefault();
      keyed.current = true;
      setActive(pickable(0, 1));
    } else if (e.key === "End") {
      e.preventDefault();
      keyed.current = true;
      setActive(pickable(opts.length - 1, -1));
    } else if (e.key === "Tab") {
      setOpen(false);
    }
  }

  return (
    <>
      <button
        ref={btn}
        type="button"
        role="combobox"
        className={cx(s.input, s.select, open && s.open, className)}
        disabled={disabled}
        autoFocus={autoFocus}
        aria-label={label}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        // No rows, no active option: an id pointing at an option that isn't rendered is worse than none.
        aria-activedescendant={open && opts.length > 0 ? `${id}-${active}` : undefined}
        // WebKit (macOS) doesn't focus a clicked button: without the focus in the click the keys and the
        // close on blur never reach a list the pointer opened. And its mousedown blurs the button when it
        // is focused, which would close the open list just before the click reopens it, so the mousedown
        // changes no focus here; `preventScroll`, as a scroll anywhere closes the list.
        onMouseDown={(e) => e.preventDefault()}
        onClick={(e) => {
          e.currentTarget.focus({ preventScroll: true });
          if (open) setOpen(false);
          else show();
        }}
        onKeyDown={onKeyDown}
        onBlur={() => setOpen(false)}
      >
        <span className={s.value}>{opts[selected]?.label}</span>
        <span className={s.chevron}>{open ? <ChevronUp size={14} aria-hidden /> : <ChevronDown size={14} aria-hidden />}</span>
      </button>
      {open &&
        createPortal(
          <div
            ref={list}
            id={id}
            role="listbox"
            aria-label={label}
            className={s.listbox}
            style={{ left: pos?.left ?? -9999, top: pos?.top ?? -9999, width: pos?.width }}
            // Keeps focus on the trigger: a click in here must not blur (and so close) the list.
            onMouseDown={(e) => e.preventDefault()}
            // See the options' onMouseMove: a wheel that starts a scroll hands the highlight back to the pointer.
            onWheel={() => {
              const now = Date.now();
              // `abs`: a clock set back must not make every later wheel event part of one run.
              const run = Math.abs(now - wheelAt.current) < WHEEL_RUN_GAP;
              wheelAt.current = now;
              if (!keyed.current) return;
              if (!run) {
                keyed.current = false;
                return;
              }
              clearTimeout(settle.current);
              settle.current = setTimeout(() => {
                if (!keyed.current) return;
                const activeId = btn.current?.getAttribute("aria-activedescendant");
                if (activeId) document.getElementById(activeId)?.scrollIntoView?.({ block: "nearest" });
              }, WHEEL_RUN_GAP);
            }}
          >
            {opts.map((o, i) => (
              <div
                key={o.value}
                id={`${id}-${i}`}
                role="option"
                aria-selected={i === selected}
                aria-disabled={o.disabled || undefined}
                title={o.title}
                className={cx(s.opt, o.disabled && s.optDisabled, i === active && s.optActive, i === selected && s.optSelected)}
                // WebKit follows a scroll with a move of its own at the resting pointer's position, aimed at whatever
                // option is now under it. After a key has moved the highlight or typed the list open, which may scroll
                // the list to it, that move must not take the highlight back: until the pointer is somewhere new, a
                // move only notes where it is. With no position seen since the list opened, the first move after such a
                // key is only noted too. A list that a key merely opened draws no such move (measured for ↓ on
                // WebKitGTK 2.52.6), so its first move is taken. A real move hands the highlight back to the pointer,
                // and so does a wheel that starts a scroll over the list: the wheel is the user's own action, the move
                // after a key's scroll is not. A wheel event less than WHEEL_RUN_GAP after the one before continues the
                // same scroll, as a trackpad's coast does past a key typed during it, and leaves the hold; once the
                // scroll has stopped, and if the hold still lasts, the list shows the active option again. With no key
                // in between, every move is taken, so where the engine sends its move after a scroll, a wheel scroll
                // under a resting pointer keeps moving the highlight.
                onMouseMove={(e) => {
                  const last = pointer.current;
                  pointer.current = { x: e.clientX, y: e.clientY };
                  if (keyed.current) {
                    if (!last || (last.x === e.clientX && last.y === e.clientY)) return;
                    keyed.current = false;
                  }
                  if (!o.disabled) setActive(i);
                }}
                onClick={() => pick(i)}
              >
                {o.label}
              </div>
            ))}
          </div>,
          document.body,
        )}
    </>
  );
}
