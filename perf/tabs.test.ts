import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0166 Tabs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0166" } });
  await measure(app, "0166 Tabs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0166 TABS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
