import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0199 Calendar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0199" } });
  await measure(app, "0199 Calendar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0199 CALENDAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
