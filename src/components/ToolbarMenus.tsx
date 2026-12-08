import type { ReactNode } from "react";

/** ツールバーのドロップダウンメニュー（ボタン＋パネル）。 */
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
  return (
    <div className="relative" data-toolbar-menu>
      <button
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
      {open && (
        <div
          className="absolute left-0 top-full z-50 mt-1 min-w-48 rounded-md border border-gray-200 bg-white p-1 shadow-lg dark:border-gray-700 dark:bg-gray-800"
          role="menu"
          onClick={(e) => e.stopPropagation()}
        >
          {children}
        </div>
      )}
    </div>
  );
}

export const toolbarMenuItemClass =
  "flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs text-gray-700 hover:bg-gray-100 disabled:opacity-40 disabled:cursor-not-allowed dark:text-gray-200 dark:hover:bg-gray-700";

export const toolbarMenuDividerClass = "my-1 h-px bg-gray-200 dark:bg-gray-700";

export const toolbarPlainClass =
  "px-3 py-1 text-xs rounded bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 disabled:opacity-40 disabled:cursor-not-allowed";
