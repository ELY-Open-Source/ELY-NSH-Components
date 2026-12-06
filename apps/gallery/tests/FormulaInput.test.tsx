import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "FormulaInput" } };

describe("FormulaInput", () => {
  test("role, label and keyboard: Return on a broken formula names the character, Return on a fixed one submits it", async () => {
    const app = await open("./editing.tsx", opts);
    await app.type("label:Probe formula", "=SUM(B2:\n");
    await app.waitFor("text:/^Formula error at character \\d+$/");
    await app.type("label:Probe formula", "B6)");
    await app.waitFor("text:/^Formula error/", { state: "gone" });
    await app.type("label:Probe formula", "\n");
    await app.waitFor("text:got=submit:=SUM(B2:B6)");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "FormulaInput" } });
    await app.waitFor("label:Mix total");
  });
});
