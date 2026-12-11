import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1622 AdasStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1622" } });
  await measure(app, "1622 AdasStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1622 ADASSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
