import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0190 Notification: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0190" } });
  await measure(app, "0190 Notification theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
