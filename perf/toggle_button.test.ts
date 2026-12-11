import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0003 ToggleButton: latches and releases", async () => {
  const app = await open("../App.tsx", { storage: { page: "0003" } });
  await app.press("0003 TOGGLEBUTTON");
  await measure(app, "0003 ToggleButton toggle", async () => {
    for (let i = 0; i < 8; i++) {
      await app.press("MUTE");
      await app.press("SOLO");
      await app.wait(100);
    }
  });
}, 60_000);
