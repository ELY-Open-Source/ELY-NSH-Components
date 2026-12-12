import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1192 SecretsManager: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1192" } });
  await measure(app, "1192 SecretsManager theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
