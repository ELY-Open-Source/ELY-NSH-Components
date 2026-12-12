import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2502 BodycamFootage: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2502" } });
  await measure(app, "2502 BodycamFootage theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
