import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0029 Combobox: filters and chooses", async () => {
  const app = await open("../App.tsx", { storage: { page: "0029" } });
  await app.press("0029 COMBOBOX");
  await measure(app, "0029 Combobox filter and choose", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:SIGNAL SOURCE >> nth=0", "OSC");
      await app.press("label:OSC 2 SAW");
      await app.type("label:SIGNAL SOURCE >> nth=0", "ZZ");
      await app.keyboard.press("escape");
      await app.wait(100);
    }
  });
}, 60_000);
