import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1946 ContentFilter: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1946" } });
  await measure(app, "1946 ContentFilter theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
