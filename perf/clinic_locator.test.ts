import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0851 ClinicLocator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0851" } });
  await measure(app, "0851 ClinicLocator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0851 CLINICLOCATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
