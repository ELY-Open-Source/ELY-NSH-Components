import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1316 LfoSection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1316" } });
  await measure(app, "1316 LfoSection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1316 LFOSECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
