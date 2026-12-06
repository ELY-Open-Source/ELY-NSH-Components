import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Kanban", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Kanban" } } });
    await app.waitFor("label:/./");
  });

  test("mod+right moves the focused card to the next column", async () => {
    const app = await open("./boards.tsx", opts("Kanban"));
    await app.waitFor("text:Probe card a");
    await app.keyboard.press("tab");
    await app.keyboard.press("cmd+right");
    await app.waitFor("text:got=move a 1 0");
  });

  test("mod+down reorders within the column, and Return presses the card", async () => {
    const app = await open("./boards.tsx", opts("Kanban"));
    await app.waitFor("text:Probe card a");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=press a");
    await app.keyboard.press("cmd+down");
    await app.waitFor("text:got=move a 0 1");
  });

  test("a drag one column right drops the card there", async () => {
    const app = await open("./boards.tsx", opts("Kanban"));
    await app.waitFor("text:Probe card a");
    await app.drag("role:button[Probe card a]", { x: 360, y: 0 });
    await app.waitFor("text:got=move a 1 0");
  });

  test("after a card moves, its next key move starts from its new column", async () => {
    const app = await open("./boards.tsx", opts("Kanban"));
    await app.waitFor("text:Probe card a");
    await app.keyboard.press("tab");
    await app.keyboard.press("cmd+right");
    await app.waitFor("text:got=move a 1 0");
    await app.keyboard.press("cmd+left");
    await app.waitFor("text:got=move a 0 0");
  });

  test("a drag below the second card drops after it", async () => {
    const app = await open("./boards.tsx", opts("Kanban"));
    await app.waitFor("text:Probe card b");
    await app.drag("role:button[Probe card a]", { x: 0, y: 160 });
    await app.waitFor("text:got=move a 0 1");
  });

  test("a drop into a column under a taller heading lands above its cards", async () => {
    const app = await open("./boards.tsx", opts("KanbanTall"));
    await app.waitFor("text:Probe card b");
    await app.drag("role:button[Probe card b]", { x: 360, y: 0 });
    await app.waitFor("text:got=move b 1 0");
  });

  test("after the app reverses the lanes, a drop still lands by each lane's own heading", async () => {
    const app = await open("./boards.tsx", opts("KanbanTall"));
    await app.waitFor("text:Probe card b");
    await app.drag("role:button[Probe card b]", { x: 360, y: 0 });
    await app.waitFor("text:got=move b 1 0");
    await app.press("role:button[Probe reverse]");
    await app.drag("role:button[Probe card b]", { x: -360, y: 0 });
    await app.waitFor("text:got=move b 0 0");
  });
});
