#[cfg(test)]
mod tests {
    use crate::costs::{
        check_budget, cost_rate, get_cost_summary, set_budget, track_cost, track_cost_direct,
    };
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicU64;

    static TEST_PATH_SEQ: AtomicU64 = AtomicU64::new(0);

    fn test_data_path() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = TEST_PATH_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "xint-rs-test-costs-{}-{nanos}-{seq}.json",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        path
    }

    #[test]
    fn test_cost_rate_search() {
        let (per_tweet, per_call) = cost_rate("search");
        assert_eq!(per_tweet, 0.005);
        assert_eq!(per_call, 0.0);
    }

    #[test]
    fn test_cost_rate_like() {
        let (per_tweet, per_call) = cost_rate("like");
        assert_eq!(per_tweet, 0.0);
        assert_eq!(per_call, 0.01);
    }

    #[test]
    fn test_cost_rate_trends() {
        let (per_tweet, per_call) = cost_rate("trends");
        assert_eq!(per_tweet, 0.0);
        assert_eq!(per_call, 0.10);
    }

    #[test]
    fn test_cost_rate_unknown() {
        let (per_tweet, per_call) = cost_rate("unknown_operation");
        assert_eq!(per_tweet, 0.005); // fallback
        assert_eq!(per_call, 0.0);
    }

    #[test]
    fn test_cost_rate_grok() {
        let (per_tweet, per_call) = cost_rate("grok_chat");
        assert_eq!(per_tweet, 0.0);
        assert_eq!(per_call, 0.001);

        let (per_tweet, per_call) = cost_rate("grok_vision");
        assert_eq!(per_tweet, 0.0);
        assert_eq!(per_call, 0.005);

        let (per_tweet, per_call) = cost_rate("xai_article");
        assert_eq!(per_tweet, 0.0);
        assert_eq!(per_call, 0.003);
    }

    #[test]
    fn test_track_cost_direct() {
        let path = test_data_path();

        let entry = track_cost_direct(
            &path,
            "grok_chat",
            "https://api.x.ai/v1/chat/completions",
            0.0042,
        );

        assert_eq!(entry.operation, "grok_chat");
        assert_eq!(entry.tweets_read, 0);
        assert!((entry.cost_usd - 0.0042).abs() < 0.000001);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_track_cost() {
        let path = test_data_path();

        let entry = track_cost(&path, "search", "/2/tweets/search/recent", 10);

        assert_eq!(entry.operation, "search");
        assert_eq!(entry.tweets_read, 10);
        assert!((entry.cost_usd - 0.05).abs() < 0.001);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_check_budget() {
        let path = test_data_path();

        let status = check_budget(&path);

        assert!(status.limit > 0.0);
        assert!(status.spent >= 0.0);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_set_budget() {
        let path = test_data_path();

        set_budget(&path, 5.0);
        let status = check_budget(&path);

        assert_eq!(status.limit, 5.0);

        // Restore default
        set_budget(&path, 1.0);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_get_cost_summary_today() {
        let path = test_data_path();

        // Track some costs first
        let _ = track_cost(&path, "search", "/test", 10);

        let summary = get_cost_summary(&path, "today");

        assert!(summary.contains("API Costs"));
        assert!(summary.contains("Today"));

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_get_cost_summary_week() {
        let path = test_data_path();

        let summary = get_cost_summary(&path, "week");

        assert!(summary.contains("API Costs"));

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_get_cost_summary_month() {
        let path = test_data_path();

        let summary = get_cost_summary(&path, "month");

        assert!(summary.contains("API Costs"));

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_get_cost_summary_all() {
        let path = test_data_path();

        let summary = get_cost_summary(&path, "all");

        assert!(summary.contains("API Costs"));
        assert!(summary.contains("All Time"));

        let _ = fs::remove_file(&path);
    }
}
