import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0676 GiftCardPurchase: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0676" } });
  await measure(app, "0676 GiftCardPurchase mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0676 GIFTCARDPURCHASE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
