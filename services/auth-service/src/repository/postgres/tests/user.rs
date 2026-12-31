use crate::domain::user::NewUser;
use crate::domain::value_objects::email::Email;
use crate::domain::value_objects::password_hash::PasswordHash;
use crate::repository::postgres::tests::setup::TestContext;
use crate::repository::postgres::user::PgUserRepository;
use crate::service::errors::RepositoryError;
use crate::service::ports::outbound::UserRepository;
use anyhow::Context;
use auth_core::{UserId, UserRole};
use std::sync::Arc;
use tokio::sync::Barrier;
use tokio::task::JoinSet;
use tokio::time::{Duration, Instant, timeout_at};
use uuid::Uuid;

#[tokio::test]
async fn create_user_success() -> anyhow::Result<()> {
    // arrange
    let (ctx, pg_repo) = init().await?;
    let user = make_user("user@example.com");

    // act
    let created_user = pg_repo.create(&user).await?;
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&ctx.pool)
        .await?;

    //assert
    assert_eq!(user.id(), created_user.id());
    assert_eq!(*created_user.role(), UserRole::Customer);
    assert_eq!(count, 1);
    Ok(())
}

#[tokio::test]
async fn create_duplicate_email() -> anyhow::Result<()> {
    // arrange
    let (ctx, pg_repo) = init().await?;
    let user1 = make_user("user@example.com");
    let user2 = make_user("user@example.com");

    let _created_user1 = pg_repo.create(&user1).await?;
    let created_user2 = pg_repo.create(&user2).await;

    assert!(matches!(
        created_user2,
        Err(RepositoryError::EmailAlreadyExists(_))
    ));

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&ctx.pool)
        .await?;
    assert_eq!(count, 1);

    Ok(())
}

#[tokio::test]
async fn create_duplicate_email_different_case() -> anyhow::Result<()> {
    let (ctx, pg_repo) = init().await?;
    let lower = make_user("user@example.com");
    let high = make_user("User@example.com");

    let _created_user1 = pg_repo.create(&lower).await?;
    let created_user2 = pg_repo.create(&high).await;

    assert!(matches!(
        created_user2,
        Err(RepositoryError::EmailAlreadyExists(_))
    ));

    Ok(())
}

#[tokio::test]
async fn find_user_by_email_success() -> anyhow::Result<()> {
    let (ctx, pg_repo) = init().await?;
    let user = make_user("user@example.com");

    let created_user = pg_repo.create(&user).await?;
    let found = pg_repo
        .find_by_email(created_user.email())
        .await?
        .context("созданный пользователь должен находиться по email")?;
    assert_eq!(created_user, found);
    assert_eq!(created_user.id(), found.id());

    Ok(())
}

#[tokio::test]
async fn find_user_by_email_not_found() -> anyhow::Result<()> {
    let (ctx, pg_repo) = init().await?;

    let email = Email::try_from("missing@example.com".to_owned())?;

    let found = pg_repo.find_by_email(&email).await?;

    assert!(found.is_none());

    Ok(())
}

#[tokio::test]
async fn find_user_by_id_success() -> anyhow::Result<()> {
    let (ctx, pg_repo) = init().await?;
    let user = make_user("user@example.com");

    let created_user = pg_repo.create(&user).await?;
    let found = pg_repo
        .find_by_id(user.id())
        .await?
        .context("созданный пользователь должен находиться по id")?;

    assert_eq!(created_user, found);
    assert_eq!(created_user.email(), found.email());

    Ok(())
}

#[tokio::test]
async fn find_user_by_id_not_found() -> anyhow::Result<()> {
    let (_ctx, pg_repo) = init().await?;

    let user = make_user("user@example.com");
    pg_repo.create(&user).await?;

    let found = pg_repo.find_by_id(UserId::from(Uuid::nil())).await?;

    assert!(found.is_none());

    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_user_registration() -> anyhow::Result<()> {
    const REQUESTS: usize = 100;
    const EMAIL: &str = "concurrent@example.com";

    let (ctx, pg_repo) = init().await?;
    let repo = Arc::new(pg_repo);
    let barrier = Arc::new(Barrier::new(REQUESTS));
    let mut tasks = JoinSet::new();

    for _ in 0..REQUESTS {
        let repo = Arc::clone(&repo);
        let barrier = Arc::clone(&barrier);
        tasks.spawn(async move {
            let user = make_user(EMAIL);
            // Ждём все задачи до того, как create() займёт соединение из пула.
            barrier.wait().await;
            repo.create(&user).await
        });
    }

    let mut created_ids = Vec::new();
    let mut duplicate_count = 0;
    let deadline = Instant::now() + Duration::from_secs(30);

    while let Some(result) = timeout_at(deadline, tasks.join_next())
        .await
        .context("регистрации не завершились за 30 секунд")?
    {
        match result? {
            Ok(user) => created_ids.push(user.id()),
            Err(RepositoryError::EmailAlreadyExists(_)) => duplicate_count += 1,
            Err(error) => return Err(error.into()),
        }
    }

    assert_eq!(created_ids.len(), 1);
    assert_eq!(duplicate_count, REQUESTS - 1);

    let saved = sqlx::query_as::<_, (Uuid, String)>("SELECT id, email FROM users")
        .fetch_all(&ctx.pool)
        .await?;
    assert_eq!(saved, [(created_ids[0].into_uuid(), EMAIL.to_owned())]);
    Ok(())
}

async fn init() -> anyhow::Result<(TestContext, PgUserRepository)> {
    let ctx = TestContext::new().await?;
    let pg_repo = PgUserRepository::new(ctx.pool.clone());
    Ok((ctx, pg_repo))
}

fn make_user(email: &str) -> NewUser {
    NewUser::new(
        email.to_owned().try_into().expect("valid test email"),
        test_hash(),
        "name".to_owned().try_into().expect("valid test name"),
        "lastname"
            .to_owned()
            .try_into()
            .expect("valid test lastname"),
    )
}

fn test_hash() -> PasswordHash {
    const PHC: &str = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdC1mb3ItdGVzdA$MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY";

    PHC.to_owned().try_into().expect("valid PHC test fixture")
}
