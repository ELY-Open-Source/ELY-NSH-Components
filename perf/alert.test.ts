import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0081 Alert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0081" } });
  await measure(app, "0081 Alert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0081 ALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
