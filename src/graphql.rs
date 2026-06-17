use async_graphql::{Context, EmptySubscription, Object, Schema};
use sqlx::SqlitePool;

use crate::models::{Evaluation, NewEvaluation, Stats, Verdict};
use crate::store;

pub type EvalSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

pub fn build_schema(pool: SqlitePool) -> EvalSchema {
    Schema::build(QueryRoot, MutationRoot, EmptySubscription)
        .data(pool)
        .finish()
}

fn pool<'a>(ctx: &Context<'a>) -> &'a SqlitePool {
    ctx.data_unchecked::<SqlitePool>()
}

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn evaluations(
        &self,
        ctx: &Context<'_>,
        #[graphql(default = 50)] limit: i64,
        #[graphql(default = 0)] offset: i64,
    ) -> async_graphql::Result<Vec<Evaluation>> {
        Ok(store::list(pool(ctx), limit, offset).await?)
    }

    async fn evaluation(&self, ctx: &Context<'_>, id: i64) -> async_graphql::Result<Evaluation> {
        Ok(store::get(pool(ctx), id).await?)
    }

    async fn stats(&self, ctx: &Context<'_>) -> async_graphql::Result<Stats> {
        Ok(store::stats(pool(ctx)).await?)
    }
}

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn create_evaluation(
        &self,
        ctx: &Context<'_>,
        input: NewEvaluation,
    ) -> async_graphql::Result<Evaluation> {
        input.validate()?;
        Ok(store::create(pool(ctx), &input).await?)
    }

    async fn add_rating(
        &self,
        ctx: &Context<'_>,
        evaluation_id: i64,
        verdict: Verdict,
        note: Option<String>,
    ) -> async_graphql::Result<Evaluation> {
        Ok(store::add_rating(pool(ctx), evaluation_id, verdict, note).await?)
    }
}
