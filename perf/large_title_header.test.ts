import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0295 LargeTitleHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0295" } });
  await measure(app, "0295 LargeTitleHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0295 LARGETITLEHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
