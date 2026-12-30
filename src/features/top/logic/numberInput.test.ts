import { describe, expect, it } from "vitest";
import { parseCount, toDigits } from "./numberInput";

describe("toDigits", () => {
  it("半角数字はそのまま返す", () => {
    expect(toDigits("120")).toBe("120");
  });

  it("全角数字は半角にする", () => {
    expect(toDigits("０１２9")).toBe("0129");
  });

  it("数字以外は取り除く", () => {
    expect(toDigits("-1a.5 あ")).toBe("15");
    expect(toDigits("abc")).toBe("");
  });

  it("4 桁を超えた分は切り捨てる", () => {
    expect(toDigits("12345")).toBe("1234");
  });
});

describe("parseCount", () => {
  it("数値にする (先頭の 0 は無視する)", () => {
    expect(parseCount("20", 0)).toBe(20);
    expect(parseCount("007", 1)).toBe(7);
  });

  it("空なら null", () => {
    expect(parseCount("", 0)).toBeNull();
  });

  it("最小値は有効、最小値未満は null", () => {
    expect(parseCount("0", 0)).toBe(0);
    expect(parseCount("1", 1)).toBe(1);
    expect(parseCount("0", 1)).toBeNull();
  });
});
