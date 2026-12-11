import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1428 ProxyStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1428" } });
  await measure(app, "1428 ProxyStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1428 PROXYSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
