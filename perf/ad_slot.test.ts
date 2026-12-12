import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2041 AdSlot: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2041" } });
  await measure(app, "2041 AdSlot theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
