import { describe, expect, it } from "vitest";

import {
  getLocalModelActionButtonClassName,
  getModelSelectItemClassName,
  localModelDropdownActionsClassName,
} from "./model-row-layout";

describe("local STT model row layout", () => {
  it("moves the selected indicator out of the local action button slot", () => {
    expect(
      getModelSelectItemClassName({
        showLocalActions: true,
        isDeprecated: false,
      }),
    ).toContain("pr-20 [&>span:first-child]:right-14");

    expect(
      getModelSelectItemClassName({
        showLocalActions: false,
        isDeprecated: false,
      }),
    ).not.toContain("[&>span:first-child]:right-14");
  });

  it("keeps the action overlay inert except for focused or hovered buttons", () => {
    expect(localModelDropdownActionsClassName).toContain("pointer-events-none");
    expect(localModelDropdownActionsClassName).not.toContain(
      "group-hover/model-row:pointer-events-auto",
    );

    const deleteButtonClassName = getLocalModelActionButtonClassName("delete");

    expect(deleteButtonClassName).toContain("pointer-events-none");
    expect(deleteButtonClassName).toContain(
      "group-hover/model-row:pointer-events-auto",
    );
    expect(deleteButtonClassName).toContain(
      "group-focus-within/model-row:pointer-events-auto",
    );
  });
});
