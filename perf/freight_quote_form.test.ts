import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0715 FreightQuoteForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0715" } });
  await measure(app, "0715 FreightQuoteForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0715 FREIGHTQUOTEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
