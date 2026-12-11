import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1344 TagFilter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1344" } });
  await measure(app, "1344 TagFilter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1344 TAGFILTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
