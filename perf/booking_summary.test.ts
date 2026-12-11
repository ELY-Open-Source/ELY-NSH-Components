import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1801 BookingSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1801" } });
  await measure(app, "1801 BookingSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1801 BOOKINGSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
