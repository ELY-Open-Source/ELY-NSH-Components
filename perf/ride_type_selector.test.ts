import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1731 RideTypeSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1731" } });
  await measure(app, "1731 RideTypeSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1731 RIDETYPESELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
