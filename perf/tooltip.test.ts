import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0080 Tooltip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0080" } });
  await measure(app, "0080 Tooltip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0080 TOOLTIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
