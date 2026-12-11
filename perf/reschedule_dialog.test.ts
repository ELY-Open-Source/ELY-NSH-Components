import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0848 RescheduleDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0848" } });
  await measure(app, "0848 RescheduleDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0848 RESCHEDULEDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
