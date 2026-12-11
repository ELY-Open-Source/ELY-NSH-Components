import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1018 StaffDirectory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1018" } });
  await measure(app, "1018 StaffDirectory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1018 STAFFDIRECTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
