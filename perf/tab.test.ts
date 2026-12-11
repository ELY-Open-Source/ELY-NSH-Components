import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0113 Tab: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0113" } });
  await measure(app, "0113 Tab mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0113 TAB");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
