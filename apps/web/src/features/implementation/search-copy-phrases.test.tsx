import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { CopySearchPhrases } from "./search-copy-phrases";

const originalClipboard = Object.getOwnPropertyDescriptor(navigator, "clipboard");
const copyLabel = /Копировать все фразы группы/;
const errorText = "Не удалось скопировать. Попробуйте ещё раз";

function setClipboard(value: { writeText: (text: string) => Promise<void> } | undefined) {
  Object.defineProperty(navigator, "clipboard", { configurable: true, value });
}

afterEach(() => {
  if (originalClipboard) Object.defineProperty(navigator, "clipboard", originalClipboard);
  else Reflect.deleteProperty(navigator, "clipboard");
});

describe("copying the current Search group's phrases", () => {
  it("waits for the clipboard and copies phrases in order", async () => {
    let finish!: () => void;
    const writeText = vi.fn(() => new Promise<void>((resolve) => { finish = resolve; }));
    setClipboard({ writeText });
    render(<CopySearchPhrases phrases={["фраза 1", "фраза 2"]} />);

    const button = screen.getByRole("button", { name: copyLabel });
    fireEvent.click(button);
    expect(writeText).toHaveBeenCalledExactlyOnceWith("фраза 1\nфраза 2");
    expect(button).toBeDisabled();
    expect(screen.queryByText("Скопировано")).not.toBeInTheDocument();

    await act(async () => finish());
    expect(screen.getByRole("button", { name: "Скопировано" })).toBeEnabled();
  });

  it("reports a rejected write and lets the user retry", async () => {
    const writeText = vi.fn<(text: string) => Promise<void>>()
      .mockRejectedValueOnce(new DOMException("Permission denied", "NotAllowedError"))
      .mockResolvedValueOnce(undefined);
    setClipboard({ writeText });
    render(<CopySearchPhrases phrases={["фраза"]} />);

    const button = screen.getByRole("button", { name: copyLabel });
    fireEvent.click(button);
    expect(await screen.findByRole("status")).toHaveTextContent(errorText);
    expect(button).toBeEnabled();
    expect(screen.queryByText("Скопировано")).not.toBeInTheDocument();

    fireEvent.click(button);
    expect(await screen.findByRole("button", { name: "Скопировано" })).toBeEnabled();
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });

  it("reports an unavailable clipboard and never shows success", () => {
    setClipboard(undefined);
    render(<CopySearchPhrases phrases={["фраза"]} />);

    const button = screen.getByRole("button", { name: copyLabel });
    fireEvent.click(button);
    expect(screen.getByRole("status")).toHaveTextContent(errorText);
    expect(button).toBeEnabled();
    expect(screen.queryByText("Скопировано")).not.toBeInTheDocument();
  });
});
