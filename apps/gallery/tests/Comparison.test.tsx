import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Comparison", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Comparison" } } });
    await app.waitFor("label:/./");
  });

  test("cells read as their column and their mark or value", async () => {
    const app = await open("./reports.tsx", opts("Comparison"));
    await app.waitFor("label:Probe stems");
    await app.waitFor("label:/^Probe free, [^8]/");
    await app.waitFor("label:Probe pro, 24");
    await app.waitFor("label:Probe free, 8");
  });

  test("its columns scroll in a named region, a Tab stop on macOS when they overflow", async () => {
    const app = await open("./reports.tsx", opts("Comparison"));
    await app.waitFor("role:region[Probe tiers]");
  });

  test("a feature without a value per column is shown as an error, not as dashes", async () => {
    const app = await open("./reports.tsx", opts("ComparisonShort"));
    await app.waitFor("text:/Probe short row/");
    await app.waitFor("text:/1/");
    if (app.shows("label:/^Probe free/")) throw new Error("the table drew around the error");
  });
});
