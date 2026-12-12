import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1976 VideoCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1976" } });
  await measure(app, "1976 VideoCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
