import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2450 PublicSentiment: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2450" } });
  await measure(app, "2450 PublicSentiment theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
