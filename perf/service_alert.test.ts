import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1761 ServiceAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1761" } });
  await measure(app, "1761 ServiceAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1761 SERVICEALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
