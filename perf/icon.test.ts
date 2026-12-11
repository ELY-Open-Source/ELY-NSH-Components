import { open, test } from "nsh/test";
import { measure } from "./measure";

const THEMES = ["AMBER", "VOLT", "PHOSPHOR", "ORTHOGRAPHIC"];

test("0090 Icon: redraws its glyphs across theme switches", async () => {
  const app = await open("../App.tsx", { storage: { page: "0090" } });
  await app.press("0090 ICON");
  await measure(app, "0090 Icon theme", async () => {
    for (const theme of [...THEMES, ...THEMES]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
