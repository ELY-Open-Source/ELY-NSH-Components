import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1508 CurtainControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1508" } });
  await measure(app, "1508 CurtainControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
