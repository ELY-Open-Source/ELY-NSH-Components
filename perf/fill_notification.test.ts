import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0388 FillNotification: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0388" } });
  await measure(app, "0388 FillNotification mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0388 FILLNOTIFICATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
