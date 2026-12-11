import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1439 RelinkMedia: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1439" } });
  await measure(app, "1439 RelinkMedia mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1439 RELINKMEDIA");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
