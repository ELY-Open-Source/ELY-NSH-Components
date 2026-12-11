import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0011 KeyCap: presses keys", async () => {
  const app = await open("../App.tsx", { storage: { page: "0011" } });
  await app.press("0011 KEYCAP");
  await measure(app, "0011 KeyCap press", async () => {
    for (let i = 0; i < 4; i++) {
      for (const key of ["ESC", "CMD", "SHIFT", "SPACE"]) {
        await app.press(key);
      }
      await app.wait(100);
    }
  });
}, 60_000);
