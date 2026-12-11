import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2332 IcingAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2332" } });
  await measure(app, "2332 IcingAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2332 ICINGALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
