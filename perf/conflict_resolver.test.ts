import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1171 ConflictResolver: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1171" } });
  await measure(app, "1171 ConflictResolver theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
