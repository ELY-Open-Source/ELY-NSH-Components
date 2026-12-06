import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Feed", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Feed" } } });
    await app.waitFor("label:/./");
  });

  test("posts read as author, time and text, and Return presses one", async () => {
    const app = await open("./boards.tsx", opts("Feed"));
    await app.waitFor("label:Probe 0, 00:00, Probe post 0");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=press 0");
  });

  test("the end asks for more until every post is held", async () => {
    const app = await open("./boards.tsx", opts("Feed"));
    await app.waitFor("text:Probe post 0");
    await app.waitFor("text:Probe post 4");
    await app.waitFor("role:button[Load more]", { state: "gone" });
  });
});
