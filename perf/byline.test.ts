import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1959 Byline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1959" } });
  await measure(app, "1959 Byline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1959 BYLINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
