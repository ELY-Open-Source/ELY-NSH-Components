import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1013 WaitlistStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1013" } });
  await measure(app, "1013 WaitlistStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1013 WAITLISTSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
