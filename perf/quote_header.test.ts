import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0361 QuoteHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0361" } });
  await measure(app, "0361 QuoteHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0361 QUOTEHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
