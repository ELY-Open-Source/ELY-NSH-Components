import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1490 StreamKeyField: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1490" } });
  await measure(app, "1490 StreamKeyField theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
