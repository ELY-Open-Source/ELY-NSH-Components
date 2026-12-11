import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2032 MediaKit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2032" } });
  await measure(app, "2032 MediaKit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2032 MEDIAKIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
