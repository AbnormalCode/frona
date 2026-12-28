import { render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { VaultItemPicker } from "@/components/vault-item-picker";

function renderPicker(touch: boolean) {
  vi.stubGlobal("matchMedia", (query: string) => ({ matches: touch && query === "(pointer: coarse)" }));
  render(<VaultItemPicker connections={[]} selection={null} onSelect={() => {}} />);
  return screen.getByRole("searchbox");
}

afterEach(() => vi.unstubAllGlobals());

describe("VaultItemPicker autofocus", () => {
  it("focuses the search box with a mouse or trackpad", () => {
    expect(renderPicker(false)).toHaveFocus();
  });

  it("leaves it unfocused on touch devices", () => {
    expect(renderPicker(true)).not.toHaveFocus();
  });
});
