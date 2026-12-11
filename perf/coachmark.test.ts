import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0194 Coachmark: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0194" } });
  await measure(app, "0194 Coachmark mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0194 COACHMARK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
