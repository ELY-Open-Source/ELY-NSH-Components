import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Spacer", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Spacer" } } });
    await app.waitFor("text:Takes");
  });

  test("grows to push its neighbours to the ends of a row", async () => {
    const app = await open("./layout.tsx", opts("Spacer"));
    await app.waitFor("text:gap=861,4,39x17");
  });
});
