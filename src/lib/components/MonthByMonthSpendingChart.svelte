<!-- @component
  This component renders the last twelve months of the user's spending and income.

  It categories all transactions in the `Income` category as income and all transactions
  in other categories as `Spending`.
  
  `monthlyStats.spending` should be positive when spending is a debit on the account.
-->

<script lang="ts">
  import { formatSignedCurrencyAmount } from "$lib/utils/format";
  import {
    Plot,
    Line,
    AxisX,
    AxisY,
    RuleX,
    Pointer,
    HTMLTooltip,
  } from "svelteplot";

  interface MonthlyStat {
    date: Date;
    income: number;
    spending: number;
  }

  interface MonthByMonthSpendingChartProps {
    monthlyStats: MonthlyStat[];
  }

  let { monthlyStats }: MonthByMonthSpendingChartProps = $props();

  // This array enables us to render the same tooltip for the income and spending lines
  const tooltipAnchors = $derived.by(() => {
    return monthlyStats.flatMap((d) => [
      { ...d, amount: d.income },
      { ...d, amount: d.spending },
    ]);
  });

  // SveltePlot wants string-indexable dictionaries
  const monthlyStatsRecord = $derived(
    monthlyStats.map((d) => Object.fromEntries(Object.entries(d))),
  );

  const formatDate = (date: Date) => {
    const monthString = date.toLocaleString("default", { month: "short" });
    return `${monthString} ${date.getFullYear()}`;
  };

  // We convert to epoch milliseconds to enable proper equality comparisons between Dates
  const monthTimestamps = $derived(monthlyStats.map((d) => d.date.getTime()));

  const amounts = $derived(
    monthlyStats.flatMap((d) => [Math.abs(d.income), Math.abs(d.spending)]),
  );
  const minAmount = $derived(Math.min(...amounts));
  const maxAmount = $derived(Math.max(...amounts));

  const getTooltipPosition = (datum: {
    date?: Date;
    amount?: number;
  }): string => {
    const date = datum?.date;
    if (!date) return "tooltip-right";

    const idx = monthTimestamps.indexOf(date.getTime());
    const horizontal = idx <= 3 ? "tooltip-left" : "tooltip-right";

    const fraction =
      ((datum.amount ?? minAmount) - minAmount) / (maxAmount - minAmount || 1);
    const vertical =
      fraction > 0.7 ? "tooltip-bottom" : fraction < 0.3 ? "tooltip-top" : "";

    return `${horizontal} ${vertical}`;
  };
</script>

<div class="container">
  <Plot
    grid
    subtitle="Month-by-month spending"
    height={320}
    marginTop={10}
    x={{ insetRight: 10 }}
    y={{ insetTop: 10, insetBottom: 10 }}
  >
    <Line
      data={monthlyStatsRecord}
      x="date"
      y="income"
      stroke="#378727"
      strokeWidth={2}
      marker="circle-stroke"
      markerScale={0.75}
    />
    <Line
      data={monthlyStatsRecord}
      x="date"
      y="spending"
      stroke="#DC1716"
      strokeWidth={2}
      marker="circle-stroke"
      markerScale={0.75}
    />
    <AxisX
      title=""
      data={monthTimestamps}
      tickFontSize={9}
      tickSize={0}
      tickFormat={(d) => formatDate(new Date(d as number))}
    />
    <AxisY
      title=""
      tickCount={6}
      tickPadding={10}
      tickFormat={(t) => `$${t as number}`}
      stroke="#AEAEAE"
    />
    {#snippet overlay()}
      <HTMLTooltip data={tooltipAnchors} x="date" y="amount">
        {#snippet children({ datum })}
          <div class={`tooltip ${getTooltipPosition(datum)}`}>
            <div class="tooltip-header">
              <p class="tooltip-header-text">
                {datum.date ? formatDate(datum.date) : "placeholder"}
              </p>
            </div>
            <div class="tooltip-data">
              <div class="tooltip-data-line">
                <p class="tooltip-data-text">Income</p>
                <p class="tooltip-data-text income">
                  {formatSignedCurrencyAmount(datum.income, true)}
                </p>
              </div>
              <div class="tooltip-data-line">
                <p class="tooltip-data-text">Spending</p>
                <p class="tooltip-data-text spending">
                  {formatSignedCurrencyAmount(datum.spending * -1, true)}
                </p>
              </div>
              <hr class="tooltip-divider" />
              <div class="tooltip-data-line">
                <p class="tooltip-data-text">Savings</p>
                <p class="tooltip-data-text savings">
                  {formatSignedCurrencyAmount(
                    datum.income - datum.spending,
                    true,
                  )}
                </p>
              </div>
            </div>
          </div>
        {/snippet}
      </HTMLTooltip>
    {/snippet}
    <Pointer data={tooltipAnchors} x="date" y="amount" maxDistance={30}>
      {#snippet children({ data })}
        <RuleX {data} x="date" opacity="0.5" stroke="#535353" />
      {/snippet}
    </Pointer>
  </Plot>
</div>

<style>
  .container {
    position: relative;
    width: 100%;
    border: 2px solid var(--grey-500);
    border-radius: 8px;
    padding: 0px 10px 10px 10px;
  }

  .tooltip {
    background-color: var(--bg-white);
    border-radius: 10px;
    line-height: 1.2;
    box-shadow: rgba(0, 0, 0, 0.25) 0px 0px 10px 0px;
    transform: translate(var(--tooltip-tx, 10px), var(--tooltip-ty, -50%));
  }

  .tooltip-left {
    --tooltip-tx: calc(-100% - 10px);
  }

  .tooltip-right {
    --tooltip-tx: 10px;
  }

  .tooltip-top {
    /* This value was found through trial-and-error and may need adjustments. */
    --tooltip-ty: calc(175% - 10px);
  }

  .tooltip-bottom {
    --tooltip-ty: 10px;
  }

  .tooltip-header {
    display: flex;
    justify-content: center;
    width: 100%;
    border-radius: 10px 10px 0px 0px;
    background-color: var(--grey-200);
  }

  .tooltip-header-text {
    color: var(--bg-white);
    font-size: 18;
    font-weight: bold;
    margin-top: 8px;
    margin-bottom: 5px;
  }

  .tooltip-data {
    font-size: 13px;
    color: var(--grey-200);
    min-width: 120px;
    margin: 3px 3px 3px 3px;
    padding-bottom: 5px;
  }

  .tooltip-data-line {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }

  .tooltip-data-text {
    margin: 1px 0px;
    white-space: nowrap;
  }

  .tooltip-divider {
    height: 1px;
    background-color: var(--grey-200);
    border: none;
  }

  .income {
    color: var(--profit-green);
  }

  .spending {
    color: var(--loss-red);
  }

  .savings {
    color: var(--savings-purple);
  }
</style>
