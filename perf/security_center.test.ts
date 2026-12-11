import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0579 SecurityCenter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0579" } });
  await measure(app, "0579 SecurityCenter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0579 SECURITYCENTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
