import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2185 ProcessMimic: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2185" } });
  await measure(app, "2185 ProcessMimic theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
