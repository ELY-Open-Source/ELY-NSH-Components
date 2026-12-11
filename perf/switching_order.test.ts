import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2308 SwitchingOrder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2308" } });
  await measure(app, "2308 SwitchingOrder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2308 SWITCHINGORDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
