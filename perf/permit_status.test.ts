import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2424 PermitStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2424" } });
  await measure(app, "2424 PermitStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2424 PERMITSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
