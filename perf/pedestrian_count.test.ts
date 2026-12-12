import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2479 PedestrianCount: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2479" } });
  await measure(app, "2479 PedestrianCount theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
