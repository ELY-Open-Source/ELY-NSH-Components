import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0793 ShiftStartCheck: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0793" } });
  await measure(app, "0793 ShiftStartCheck mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0793 SHIFTSTARTCHECK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
