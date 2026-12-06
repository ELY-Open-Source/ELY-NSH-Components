import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("MaskedInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "MaskedInput" } } });
    await app.waitFor("label:Session date");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("MaskedInput"));
    await app.keyboard.press("tab");
    await app.type("label:Date", "20261205");
    await app.waitFor("text:date=2026-12-05");
    await app.waitFor("text:dated=2026-12-05");
  });

  test("a pasted digit that equals a fixed digit fills a slot", async () => {
    const app = await open("./inputs.tsx", opts("MaskedInput"));
    await app.type("label:Fixed", "121");
    await app.waitFor("text:fixed=1211");
  });

  test("its own formatted value pasted back round-trips", async () => {
    const app = await open("./inputs.tsx", opts("MaskedInput"));
    await app.paste("label:Fixed", { text: "1213" });
    await app.waitFor("text:fixed=1213");
  });
});
