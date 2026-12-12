import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1757 TicketPurchase: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1757" } });
  await measure(app, "1757 TicketPurchase theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
