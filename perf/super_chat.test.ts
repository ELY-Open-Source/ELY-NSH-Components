import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2036 SuperChat: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2036" } });
  await measure(app, "2036 SuperChat theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
