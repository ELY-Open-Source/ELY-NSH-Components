import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1065 DateRangeBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1065" } });
  await measure(app, "1065 DateRangeBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1065 DATERANGEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
