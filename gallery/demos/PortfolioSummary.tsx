import { View } from "nsh";
import { PortfolioSummary } from "ely/finance";
import { sample } from "../samples/finance";

/** 0399 PortfolioSummary: the portfolio's value with its day change and trend on a stat card, cash, invested and P&L in a strip beside. */
export function Demo() {
  return (
    <View class="gap-6">
      <PortfolioSummary value={sample.portfolio_value} change={sample.portfolio_change} trend={[231, 236, 233, 240, 244, 248.3]} figures={sample.portfolio_figures} />
      <PortfolioSummary value={sample.portfolio_value} change={sample.portfolio_loss} trend={[252, 250, 251, 249, 248.3]} figures={sample.portfolio_figures} variant="ink" />
    </View>
  );
}
