import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1538 HomeSwitcher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1538" } });
  await measure(app, "1538 HomeSwitcher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1538 HOMESWITCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
