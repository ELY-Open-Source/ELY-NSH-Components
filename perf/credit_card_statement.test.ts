import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0524 CreditCardStatement: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0524" } });
  await measure(app, "0524 CreditCardStatement mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0524 CREDITCARDSTATEMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
