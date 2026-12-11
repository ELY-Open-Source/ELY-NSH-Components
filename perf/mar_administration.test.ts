import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0902 MarAdministration: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0902" } });
  await measure(app, "0902 MarAdministration mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0902 MARADMINISTRATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
