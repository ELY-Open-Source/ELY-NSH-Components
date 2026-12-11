import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1543 DoorbellRing: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1543" } });
  await measure(app, "1543 DoorbellRing mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1543 DOORBELLRING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
