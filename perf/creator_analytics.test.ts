import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2022 CreatorAnalytics: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2022" } });
  await measure(app, "2022 CreatorAnalytics theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
