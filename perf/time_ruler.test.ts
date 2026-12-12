import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1279 TimeRuler: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1279" } });
  await measure(app, "1279 TimeRuler theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
