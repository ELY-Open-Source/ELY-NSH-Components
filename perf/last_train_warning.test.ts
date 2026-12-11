import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1765 LastTrainWarning: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1765" } });
  await measure(app, "1765 LastTrainWarning mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1765 LASTTRAINWARNING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
