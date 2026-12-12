import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2624 UsageByTeam: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2624" } });
  await measure(app, "2624 UsageByTeam theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
