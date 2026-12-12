import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2639 IncidentReview: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2639" } });
  await measure(app, "2639 IncidentReview theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
