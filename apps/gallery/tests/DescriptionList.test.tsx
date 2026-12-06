import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("DescriptionList", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DescriptionList" } } });
    await app.waitFor("role:group");
  });

  test("each term sits with its value in a named list", async () => {
    const app = await open("./data.tsx", opts("DescriptionList"));
    await app.waitFor("role:group[Probe props]");
    await app.waitFor("text:48000");
    await app.waitFor("text:24");
  });
});
