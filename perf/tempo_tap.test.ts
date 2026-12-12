import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0336 TempoTap: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0336" } });
  await measure(app, "0336 TempoTap theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
