import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2297 ShiftLogbook: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2297" } });
  await measure(app, "2297 ShiftLogbook mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2297 SHIFTLOGBOOK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
