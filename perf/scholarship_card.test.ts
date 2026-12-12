import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1011 ScholarshipCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1011" } });
  await measure(app, "1011 ScholarshipCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
