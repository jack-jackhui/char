import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
} from "@hypr/ui/components/ui/select";

describe("SelectItem indicator positioning", () => {
  afterEach(() => {
    cleanup();
  });

  it("allows a row with trailing actions to reserve a separate indicator slot", () => {
    render(
      <Select defaultOpen defaultValue="local-model">
        <SelectTrigger aria-label="Model" />
        <SelectContent>
          <SelectItem value="local-model" indicatorClassName="right-14">
            Local model
          </SelectItem>
        </SelectContent>
      </Select>,
    );

    const item = screen.getByRole("option", { name: "Local model" });
    const indicator = item.firstElementChild;

    expect(indicator?.classList.contains("right-14")).toBe(true);
    expect(indicator?.classList.contains("right-2")).toBe(false);
  });
});
