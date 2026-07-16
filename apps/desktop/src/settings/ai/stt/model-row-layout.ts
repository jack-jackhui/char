import { cn } from "@hypr/utils";

export function getModelSelectItemClassName({
  showLocalActions,
  isDeprecated,
}: {
  showLocalActions: boolean;
  isDeprecated: boolean;
}) {
  return cn([
    "group-hover/model-row:bg-accent group-hover/model-row:text-accent-foreground",
    showLocalActions && "pr-20 [&>span:first-child]:right-14",
    isDeprecated && "text-muted-foreground focus:text-muted-foreground",
  ]);
}

export const localModelDropdownActionsClassName = cn([
  "absolute top-0 right-0 bottom-0 z-10 flex items-center justify-end gap-1 rounded-r-full pl-6",
  "pointer-events-none opacity-0 transition-opacity duration-150",
  "group-focus-within/model-row:opacity-100 group-hover/model-row:opacity-100",
]);

export function getLocalModelActionButtonClassName(tone: "default" | "delete") {
  return cn([
    "pointer-events-none flex size-6 items-center justify-center rounded-full",
    "group-focus-within/model-row:pointer-events-auto group-hover/model-row:pointer-events-auto",
    tone === "delete"
      ? "text-red-500 hover:text-red-600"
      : "text-muted-foreground hover:text-foreground",
  ]);
}
