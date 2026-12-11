import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { initTheme, setTheme, useThemePref } from "./theme";

// No store plugin here: lib/kv falls back to localStorage (`kv:` prefix).
vi.mock("@tauri-apps/plugin-store", () => ({ load: vi.fn(() => Promise.reject(new Error("not in tauri"))) }));

const events = vi.hoisted(() => ({ emitThemeChanged: vi.fn(), onThemeChanged: vi.fn() }));
vi.mock("../api/events", () => events);

const flush = () => new Promise((r) => setTimeout(r, 0));

afterEach(() => {
  setTheme("system");
  localStorage.clear();
});

describe("setTheme", () => {
  it("mirrors the preference into the kv store for the native window colour", async () => {
    setTheme("dark");
    await flush();
    expect(localStorage.getItem("theme")).toBe("dark");
    expect(localStorage.getItem("kv:theme")).toBe(JSON.stringify("dark"));

    setTheme("system");
    await flush();
    expect(localStorage.getItem("theme")).toBeNull();
    expect(localStorage.getItem("kv:theme")).toBe("null");
  });
});

describe("the theme across windows", () => {
  it("tells the other windows the preference it was given", () => {
    setTheme("dark");
    expect(events.emitThemeChanged).toHaveBeenLastCalledWith("dark");
  });

  it("takes a preference set in another window, and nothing else", () => {
    initTheme();
    const heard = events.onThemeChanged.mock.lastCall![0] as (pref: unknown) => void;
    heard("dark");
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(localStorage.getItem("theme")).toBe("dark");

    heard("sepia");
    expect(document.documentElement.dataset.theme).toBe("dark");

    heard("system");
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(localStorage.getItem("theme")).toBeNull();
  });
});

describe("useThemePref", () => {
  it("follows a preference set in another window", () => {
    initTheme();
    const heard = events.onThemeChanged.mock.lastCall![0] as (pref: unknown) => void;
    const { result } = renderHook(useThemePref);
    expect(result.current).toBe("system");
    act(() => heard("dark"));
    expect(result.current).toBe("dark");
  });
});

describe("a localStorage that throws", () => {
  it("leaves the module importable, on the default preference", async () => {
    const denied = () => {
      throw new Error("access denied");
    };
    const spies = (["getItem", "setItem", "removeItem"] as const).map((m) => vi.spyOn(Storage.prototype, m).mockImplementation(denied));
    try {
      vi.resetModules();
      const mod = await import("./theme");
      expect(mod.getThemePref()).toBe("system");
      expect(() => mod.setTheme("dark")).not.toThrow();
    } finally {
      spies.forEach((s) => s.mockRestore());
    }
  });
});
