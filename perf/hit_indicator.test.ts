import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2080 HitIndicator: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2080" } });
  await measure(app, "2080 HitIndicator theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
