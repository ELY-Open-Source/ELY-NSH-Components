import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0471 SupportTicketForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0471" } });
  await measure(app, "0471 SupportTicketForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0471 SUPPORTTICKETFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
