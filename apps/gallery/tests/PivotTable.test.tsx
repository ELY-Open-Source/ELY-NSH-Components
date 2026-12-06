import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("PivotTable", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PivotTable" } } });
    await app.waitFor("label:/./");
  });

  test("records sum by row and column with totals", async () => {
    const app = await open("./data.tsx", opts("PivotTable"));
    await app.waitFor("text:Bass");
    await app.waitFor("text:Keys");
    await app.waitFor("text:6");
    expect(app.texts().filter((t) => t === "3").length).toBeGreaterThanOrEqual(4);
  });
});
