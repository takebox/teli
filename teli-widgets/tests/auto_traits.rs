use core::panic::{RefUnwindSafe, UnwindSafe};

use teli_widgets::barchart::BarChart;
use teli_widgets::block::Block;
use teli_widgets::calendar::{CalendarEventStore, Monthly};
use teli_widgets::canvas::{Canvas, Context};
use teli_widgets::chart::Chart;
use teli_widgets::gauge::{Gauge, LineGauge};
use teli_widgets::list::List;
use teli_widgets::paragraph::Paragraph;
use teli_widgets::sparkline::Sparkline;
use teli_widgets::table::Table;
use teli_widgets::tabs::Tabs;

/// A compile-time assertion for checking that the given type implements the auto traits.
const fn assert_auto_traits<T: Send + Sync + UnwindSafe + RefUnwindSafe>() {}

#[test]
fn block_backed_widgets_keep_auto_traits() {
    // This covers the widgets that store `Block`, and therefore `Shadow`. These auto traits are
    // part of the public API surface: downstream code can require `Paragraph<'static>: Send`, for
    // example. Keep this test near the public `teli::widgets` re-exports so changes to private
    // `Block` fields do not silently break those bounds.
    assert_auto_traits::<Block<'static>>();
    assert_auto_traits::<Paragraph<'static>>();
    assert_auto_traits::<Table<'static>>();
    assert_auto_traits::<Sparkline<'static>>();
    assert_auto_traits::<LineGauge<'static>>();
    assert_auto_traits::<Chart<'static>>();
    assert_auto_traits::<BarChart<'static>>();
    assert_auto_traits::<Canvas<'static, fn(&mut Context)>>();
    assert_auto_traits::<List<'static>>();
    assert_auto_traits::<Monthly<'static, CalendarEventStore>>();
    assert_auto_traits::<Gauge<'static>>();
    assert_auto_traits::<Tabs<'static>>();
}
