import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";

/** ツールバーのドロップダウンメニュー（ボタン＋画面固定パネル）。
 * パネルはポータルで body 直下に描画し、ヘッダーの overflow にクリップされない。 */
export function ToolbarMenu({
  label,
  open,
  onToggle,
  children,
}: {
  label: string;
  open: boolean;
  onToggle: () => void;
  children: ReactNode;
}) {
  const triggerRef = useRef<HTMLButtonElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ top: number; left: number } | null>(null);

  // 開くたびにトリガー下へ配置し、画面右端からはみ出さないよう左位置を調整する
  useLayoutEffect(() => {
    if (!open || !triggerRef.current) {
      setPos(null);
      return;
    }
    const rect = triggerRef.current.getBoundingClientRect();
    let left = rect.left;
    const panelWidth = panelRef.current?.offsetWidth ?? 192;
    if (left + panelWidth > window.innerWidth - 8) {
      left = Math.max(8, window.innerWidth - panelWidth - 8);
    }
    setPos({ top: rect.bottom + 4, left });
  }, [open]);

  // スクロール・リサイズ時は位置がずれるため閉じる（パネル内スクロールは除く）
  useEffect(() => {
    if (!open) return;
    const close = () => onToggle();
    const onScroll = (e: Event) => {
      if (e.target instanceof Node && panelRef.current?.contains(e.target)) return;
      close();
    };
    document.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", close);
    return () => {
      document.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", close);
    };
  }, [open, onToggle]);

  return (
    <div className="relative" data-toolbar-menu>
      <button
        ref={triggerRef}
        onClick={(e) => {
          e.stopPropagation();
          onToggle();
        }}
        className="px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 whitespace-nowrap"
        aria-haspopup="menu"
        aria-expanded={open}
      >
        {label} ▾
      </button>
      {open &&
        createPortal(
          <div
            ref={panelRef}
            data-toolbar-menu
            className="fixed z-50 min-w-48 overflow-y-auto rounded-md border border-gray-200 bg-white p-1 shadow-lg dark:border-gray-700 dark:bg-gray-800"
            style={
              pos
                ? {
                    top: pos.top,
                    left: pos.left,
                    maxHeight: Math.max(120, window.innerHeight - pos.top - 8),
                  }
                : { visibility: "hidden", top: 0, left: 0 }
            }
            role="menu"
            onClick={(e) => e.stopPropagation()}
          >
            {children}
          </div>,
          document.body,
        )}
    </div>
  );
}

export const toolbarMenuItemClass =
  "flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs text-gray-700 hover:bg-gray-100 disabled:opacity-40 disabled:cursor-not-allowed dark:text-gray-200 dark:hover:bg-gray-700";

export const toolbarMenuDividerClass = "my-1 h-px bg-gray-200 dark:bg-gray-700";

export const toolbarPlainClass =
  "px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 disabled:opacity-40 disabled:cursor-not-allowed";
