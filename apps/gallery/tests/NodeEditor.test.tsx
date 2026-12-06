import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "NodeEditor" } };

describe("NodeEditor", () => {
  test("an output then an input link them; the linked input pressed alone unlinks", async () => {
    const app = await open("./editing.tsx", opts);
    await app.waitFor("role:group[Probe graph]");
    await app.press("label:Probe A output out");
    await app.press("label:Probe B input in");
    await app.waitFor("text:got=connect:a.0>b.0");
    await app.waitFor("label:Probe B input in, Probe A out to Probe B in");
    await app.press("label:/^Probe B input in/");
    await app.waitFor("text:got=disconnect:a>b");
  });

  test("Escape drops a chosen output", async () => {
    const app = await open("./editing.tsx", opts);
    await app.press("label:Probe A output out");
    await app.keyboard.press("escape");
    await app.press("label:Probe B input in");
    await app.wait(100);
    await app.waitFor("text:got=none");
  });

  test("role, label and keyboard: a focused header moves its node by the arrows", async () => {
    const app = await open("./editing.tsx", opts);
    await app.waitFor("role:header[Probe A]");
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:got=move:a,8,0");
    await app.keyboard.press("down");
    await app.waitFor("text:got=move:a,8,8");
  });

  test("a header drag moves its node", async () => {
    const app = await open("./editing.tsx", opts);
    await app.drag("role:header[Probe A]", { x: 40, y: 64 });
    await app.waitFor("text:/^got=move:a,/");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "NodeEditor" } });
    await app.waitFor("role:group[Signal chain]");
  });
});
