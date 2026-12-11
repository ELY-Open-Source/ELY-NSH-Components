import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2225 ShiftReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2225" } });
  await measure(app, "2225 ShiftReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2225 SHIFTREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
