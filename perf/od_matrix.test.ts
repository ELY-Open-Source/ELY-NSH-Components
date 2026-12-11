import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2486 OdMatrix: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2486" } });
  await measure(app, "2486 OdMatrix mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2486 ODMATRIX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
