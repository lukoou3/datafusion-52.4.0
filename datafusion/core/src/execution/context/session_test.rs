use crate::prelude::{CsvReadOptions, SessionContext};

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use arrow::record_batch::RecordBatch;
    use arrow::util::pretty;
    use env_logger;

    #[tokio::test]
    async fn test_base_query() -> datafusion_common::Result<()> {
        env_logger::Builder::from_env(
            env_logger::Env::default().default_filter_or("datafusion=debug")
        ).init();

        let ctx = SessionContext::new();

        println!("{:?}", std::path::absolute(Path::new("tests/data/example.csv"))?);
        ctx.register_csv("example", "tests/data/example.csv", CsvReadOptions::new()).await?;

        // create a plan
        let df = ctx.sql("select a, b, c, c + 10 as c2, 10 + 2 as c3 from example").await?;
        let schema = df.schema();
        println!("{}", schema.tree_string());

        // execute the plan
        let results: Vec<RecordBatch> = df.collect().await?;

        // format the results
        let pretty_results = pretty::pretty_format_batches(&results)?.to_string();
        println!("{}", pretty_results);

        Ok(())
    }
}