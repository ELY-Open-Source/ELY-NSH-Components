import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0892 QcLeveyJennings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0892" } });
  await measure(app, "0892 QcLeveyJennings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0892 QCLEVEYJENNINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
