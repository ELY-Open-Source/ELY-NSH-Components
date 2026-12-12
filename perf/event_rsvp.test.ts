import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1910 EventRsvp: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1910" } });
  await measure(app, "1910 EventRsvp theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
