# Резервни копия на базата (doshop)

Три начина — допълват се:

## 1. От админ панела (препоръчително)

**Настройки → таб „S3 архивиране“** — S3-съвместимо хранилище (AWS S3,
MinIO, Cloudflare R2; за R2 регионът е `auto`): endpoint, регион, bucket,
Access key ID, Secret access key и prefix (`backups/` по подразбиране).
„Направи backup сега“ качва пълния JSON дъмп чрез SigV4 PUT и показва
адреса на обекта.

**Настройки → „Направи backup в R2“** — същият JSON дъмп към Cloudflare R2
(същата кофа като снимките на продуктите, папка `backups/`; нужни са R2
настройки от Настройки → R2).

## 2. Локално, от командния ред

```bash
./scripts/backup.sh                    # SurrealQL дъмп в backups/doshop-<дата>.surql
./scripts/restore.sh backups/doshop-20261214-162829.surql
```

`backup.sh` изтегля пълния dump от контейнера с SurrealDB (`surreal export`),
пази последните 14 копия. Променливи: `SURREAL_CONTAINER`, `SURREAL_NS`,
`SURREAL_DB`, `SURREAL_USER`, `SURREAL_PASS`.

## Възстановяване

`restore.sh` премахва базата (`REMOVE DATABASE`) и импортира копието —
връща състоянието към момента на дъмпа (записите, създадени по-късно, се
губят). Схемата се създава от дъмпа; при нов сървър миграциите на
приложението са идемпотентни.

За верификация: след restore проверете `SELECT count() FROM product GROUP ALL`.
