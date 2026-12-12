import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1065 DateRangeBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1065" } });
  await measure(app, "1065 DateRangeBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
