import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2503 RadioChannels: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2503" } });
  await measure(app, "2503 RadioChannels theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
