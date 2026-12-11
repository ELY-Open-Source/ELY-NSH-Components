import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0185 ActionSheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0185" } });
  await measure(app, "0185 ActionSheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0185 ACTIONSHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
