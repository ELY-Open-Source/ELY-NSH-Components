import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2396 ReservoirMap: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2396" } });
  await measure(app, "2396 ReservoirMap theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
