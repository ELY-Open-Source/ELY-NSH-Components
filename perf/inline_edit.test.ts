import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0024 InlineEdit: opens, saves and cancels", async () => {
  const app = await open("../App.tsx", { storage: { page: "0024" } });
  await app.press("0024 INLINEEDIT");
  await measure(app, "0024 InlineEdit edit", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:EDIT BENCH NAME >> nth=0");
      await app.type("label:EDIT BENCH NAME >> nth=0", `BENCH-0${i}\n`);
      await app.press("label:EDIT CHANNEL TITLE");
      await app.keyboard.press("escape");
      await app.wait(100);
    }
  });
}, 60_000);
