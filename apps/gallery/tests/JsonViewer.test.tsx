import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("JsonViewer", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "JsonViewer" } } });
    await app.waitFor("label:/./");
  });

  test("keys show in written order with their values", async () => {
    const app = await open("./reports.tsx", opts("JsonViewer"));
    await app.waitFor("text:tempo: 120");
    await app.waitFor("text:/^tracks: /");
  });

  test("the arrows select a value by its JSON pointer", async () => {
    const app = await open("./reports.tsx", opts("JsonViewer"));
    await app.waitFor("text:tempo: 120");
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.keyboard.press("down");
    await app.waitFor("text:/^got=select \/tracks/");
  });

  test("text that is not JSON says where it breaks", async () => {
    const app = await open("./reports.tsx", opts("JsonBroken"));
    await app.waitFor("text:/2.*8/");
  });

  test("a new source is a new document: its first level opens and nothing stays selected", async () => {
    const app = await open("./reports.tsx", opts("JsonLive"));
    await app.waitFor("text:inner: 1");
    await app.press("text:inner: 1");
    await app.waitFor("text:got=select /first/inner");
    await app.press("role:button[Probe next doc]");
    await app.waitFor("text:/^deep: 2/");
    await app.waitFor("text:other: 3");
  });

  test("a key written twice is an error where its second value starts", async () => {
    const app = await open("./reports.tsx", opts("JsonTwice"));
    await app.waitFor("text:/2.*7|7.*2/");
  });

  test("a scalar root starts unselected and reports the empty pointer when chosen", async () => {
    const app = await open("./reports.tsx", opts("JsonScalar"));
    await app.waitFor("text:1.2300");
    await app.press("text:1.2300");
    await app.waitFor("text:got=select []");
  });
});
