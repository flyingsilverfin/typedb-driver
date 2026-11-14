/*
 * Licensed to the Apache Software Foundation (ASF) under one
 * or more contributor license agreements.  See the NOTICE file
 * distributed with this work for additional information
 * regarding copyright ownership.  The ASF licenses this file
 * to you under the Apache License, Version 2.0 (the
 * "License"); you may not use this file except in compliance
 * with the License.  You may obtain a copy of the License at
 *
 *   http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing,
 * software distributed under the License is distributed on an
 * "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
 * KIND, either express or implied.  See the License for the
 * specific language governing permissions and limitations
 * under the License.
 */

use itertools::Itertools;
use typedb_protocol::{
    ExtensionVersion::Extension, Version::Version, authentication, connection, database, database_manager, migration,
    query::initial_res::Res, server, server_manager, transaction, user, user_manager,
};
use uuid::Uuid;

use super::{FromProto, IntoProto, TryFromProto, TryIntoProto};
use crate::{
    Credentials,
    analyze::pipeline::Pipeline,
    answer::{QueryType, concept_document::ConceptDocumentHeader, concept_row::ConceptRowHeader},
    common::{RequestID, Result, info::DatabaseInfo},
    connection::{
        message::{
            AnalyzeResponse, DatabaseExportResponse, DatabaseImportRequest, EncodedReqPart, ImportClient,
            MigrationImportClient, MigrationImportClientReq, QueryRequest, QueryResponse, Request, Response,
            TransactionRequest, TransactionResponse,
        },
        server::{Server, server_version::ServerVersion},
    },
    error::{ConnectionError, InternalError, ServerError},
    given::{GivenRow, GivenRowEntry, GivenRows},
    info::UserInfo,
};

impl TryIntoProto<connection::open::Req> for Request {
    fn try_into_proto(self) -> Result<connection::open::Req> {
        match self {
            Self::ConnectionOpen { driver_lang, driver_version, credentials } => Ok(connection::open::Req {
                version: Version.into(),
                extension_version: Extension.into(),
                driver_lang,
                driver_version,
                authentication: Some(credentials.try_into_proto()?),
            }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<server_manager::all::Req> for Request {
    fn try_into_proto(self) -> Result<server_manager::all::Req> {
        match self {
            Self::ServersAll => Ok(server_manager::all::Req {}),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<server_manager::get::Req> for Request {
    fn try_into_proto(self) -> Result<server_manager::get::Req> {
        match self {
            Self::ServersGet => Ok(server_manager::get::Req {}),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<server::version::Req> for Request {
    fn try_into_proto(self) -> Result<server::version::Req> {
        match self {
            Self::ServerVersion => Ok(server::version::Req {}),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<database_manager::all::Req> for Request {
    fn try_into_proto(self) -> Result<database_manager::all::Req> {
        match self {
            Self::DatabasesAll => Ok(database_manager::all::Req {}),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<database_manager::get::Req> for Request {
    fn try_into_proto(self) -> Result<database_manager::get::Req> {
        match self {
            Self::DatabaseGet { database_name } => Ok(database_manager::get::Req { name: database_name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<database_manager::contains::Req> for Request {
    fn try_into_proto(self) -> Result<database_manager::contains::Req> {
        match self {
            Self::DatabasesContains { database_name } => Ok(database_manager::contains::Req { name: database_name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<database_manager::create::Req> for Request {
    fn try_into_proto(self) -> Result<database_manager::create::Req> {
        match self {
            Self::DatabaseCreate { database_name } => Ok(database_manager::create::Req { name: database_name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl IntoProto<ImportClient> for DatabaseImportRequest {
    fn into_proto(self) -> ImportClient {
        let req = match self {
            DatabaseImportRequest::Initial { name, schema } => {
                MigrationImportClientReq::InitialReq(migration::import::client::InitialReq { name, schema })
            }
            DatabaseImportRequest::ItemPart { items } => MigrationImportClientReq::ReqPart(EncodedReqPart { items }),
            DatabaseImportRequest::Done => MigrationImportClientReq::Done(migration::import::client::Done {}),
        };
        ImportClient { client: Some(MigrationImportClient { client: Some(req) }) }
    }
}

impl TryIntoProto<database::delete::Req> for Request {
    fn try_into_proto(self) -> Result<database::delete::Req> {
        match self {
            Self::DatabaseDelete { database_name } => Ok(database::delete::Req { name: database_name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<database::schema::Req> for Request {
    fn try_into_proto(self) -> Result<database::schema::Req> {
        match self {
            Self::DatabaseSchema { database_name } => Ok(database::schema::Req { name: database_name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<database::type_schema::Req> for Request {
    fn try_into_proto(self) -> Result<database::type_schema::Req> {
        match self {
            Self::DatabaseTypeSchema { database_name } => Ok(database::type_schema::Req { name: database_name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<database::export::Req> for Request {
    fn try_into_proto(self) -> Result<database::export::Req> {
        match self {
            Self::DatabaseExport { database_name } => {
                Ok(database::export::Req { req: Some(migration::export::Req { name: database_name }) })
            }
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<transaction::Client> for Request {
    fn try_into_proto(self) -> Result<transaction::Client> {
        match self {
            Self::Transaction(transaction_req) => Ok(transaction::Client { reqs: vec![transaction_req.into_proto()] }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl IntoProto<transaction::Req> for TransactionRequest {
    fn into_proto(self) -> transaction::Req {
        let mut request_id = None;

        let req = match self {
            Self::Open { database, transaction_type, options, network_latency } => {
                transaction::req::Req::OpenReq(transaction::open::Req {
                    database,
                    r#type: transaction_type.into_proto(),
                    options: Some(options.into_proto()),
                    network_latency_millis: network_latency.as_millis() as u64,
                })
            }
            Self::Commit => transaction::req::Req::CommitReq(transaction::commit::Req {}),
            Self::Rollback => transaction::req::Req::RollbackReq(transaction::rollback::Req {}),
            Self::Analyze { query } => {
                transaction::req::Req::AnalyzeReq(typedb_protocol::analyze::Req { query, options: None })
            }
            Self::Query(query_request) => transaction::req::Req::QueryReq(query_request.into_proto()),
            Self::Stream { request_id: req_id } => {
                request_id = Some(req_id);
                transaction::req::Req::StreamReq(transaction::stream_signal::Req {})
            }
        };

        transaction::Req {
            req_id: request_id.unwrap_or_else(RequestID::generate).into(),
            metadata: Default::default(),
            req: Some(req),
        }
    }
}

impl IntoProto<typedb_protocol::query::Req> for QueryRequest {
    fn into_proto(self) -> typedb_protocol::query::Req {
        match self {
            QueryRequest::Query { query, options, rows } => typedb_protocol::query::Req {
                query,
                options: Some(options.into_proto()),
                given: rows.map(|r| r.into_proto()),
            },
        }
    }
}

impl IntoProto<typedb_protocol::query::req::GivenRows> for GivenRows {
    fn into_proto(self) -> typedb_protocol::query::req::GivenRows {
        let variables = self.header.variables.clone();
        let rows = self.rows.into_iter().map(|row| row.into_proto()).collect();
        typedb_protocol::query::req::GivenRows { variables, rows }
    }
}

impl IntoProto<typedb_protocol::query::req::GivenRow> for Vec<GivenRowEntry> {
    fn into_proto(self) -> typedb_protocol::query::req::GivenRow {
        let entries = self.into_iter().map(|entry| entry.into_proto()).collect();
        typedb_protocol::query::req::GivenRow { entries }
    }
}

impl IntoProto<typedb_protocol::query::req::GivenEntry> for GivenRowEntry {
    fn into_proto(self) -> typedb_protocol::query::req::GivenEntry {
        use typedb_protocol::{
            Thing as ThingProto, query::req::given_entry::Entry as EntryProto, thing::Thing as ThingProtoInner,
        };
        let inner = match self {
            GivenRowEntry::Empty => EntryProto::Empty(typedb_protocol::query::req::given_entry::EmptyEntry {}),
            GivenRowEntry::Value(value) => EntryProto::Value(value.into_proto()),
            GivenRowEntry::Entity(entity) => {
                let thing = ThingProtoInner::Entity(entity.into_proto());
                EntryProto::Thing(ThingProto { thing: Some(thing) })
            }
            GivenRowEntry::Relation(relation) => {
                let thing = ThingProtoInner::Relation(relation.into_proto());
                EntryProto::Thing(ThingProto { thing: Some(thing) })
            }
            GivenRowEntry::Attribute(attribute) => {
                let thing = ThingProtoInner::Attribute(attribute.into_proto());
                EntryProto::Thing(ThingProto { thing: Some(thing) })
            }
        };
        typedb_protocol::query::req::GivenEntry { entry: Some(inner) }
    }
}

impl TryIntoProto<user_manager::all::Req> for Request {
    fn try_into_proto(self) -> Result<user_manager::all::Req> {
        match self {
            Self::UsersAll => Ok(user_manager::all::Req {}),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<user_manager::get::Req> for Request {
    fn try_into_proto(self) -> Result<user_manager::get::Req> {
        match self {
            Self::UsersGet { name } => Ok(user_manager::get::Req { name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<user_manager::contains::Req> for Request {
    fn try_into_proto(self) -> Result<user_manager::contains::Req> {
        match self {
            Self::UsersContains { name } => Ok(user_manager::contains::Req { name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<user_manager::create::Req> for Request {
    fn try_into_proto(self) -> Result<user_manager::create::Req> {
        match self {
            Self::UsersCreate { user } => Ok(user_manager::create::Req {
                user: Some(typedb_protocol::User { name: user.name, password: user.password }),
            }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<user::update::Req> for Request {
    fn try_into_proto(self) -> Result<user::update::Req> {
        match self {
            Self::UsersUpdate { username, user } => Ok(user::update::Req {
                name: username,
                user: Some(typedb_protocol::User { name: user.name, password: user.password }),
            }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<user::delete::Req> for Request {
    fn try_into_proto(self) -> Result<user::delete::Req> {
        match self {
            Self::UsersDelete { name } => Ok(user::delete::Req { name }),
            other => Err(InternalError::UnexpectedRequestType { request_type: format!("{other:?}") }.into()),
        }
    }
}

impl TryIntoProto<authentication::token::create::Req> for Credentials {
    fn try_into_proto(self) -> Result<authentication::token::create::Req> {
        Ok(authentication::token::create::Req {
            credentials: Some(authentication::token::create::req::Credentials::Password(
                authentication::token::create::req::Password {
                    username: self.username().to_owned(),
                    password: self.password().to_owned(),
                },
            )),
        })
    }
}

impl TryFromProto<connection::open::Res> for Response {
    fn try_from_proto(proto: connection::open::Res) -> Result<Self> {
        let servers = proto
            .servers_all
            .ok_or(ConnectionError::MissingResponseField { field: "servers_all" })?
            .servers
            .into_iter()
            .map(|server_proto| Server::try_from_proto(server_proto))
            .try_collect()?;
        Ok(Self::ConnectionOpen {
            connection_id: Uuid::from_slice(
                proto
                    .connection_id
                    .ok_or(ConnectionError::MissingResponseField { field: "connection_id" })?
                    .id
                    .as_slice(),
            )
            .expect("Expected connection id creation"),
            server_duration_millis: proto.server_duration_millis,
            servers,
        })
    }
}

impl TryFromProto<server_manager::all::Res> for Response {
    fn try_from_proto(proto: server_manager::all::Res) -> Result<Self> {
        let server_manager::all::Res { servers } = proto;
        let servers = servers.into_iter().map(|server| Server::try_from_proto(server)).try_collect()?;
        Ok(Self::ServersAll { servers })
    }
}

impl TryFromProto<server_manager::get::Res> for Response {
    fn try_from_proto(proto: server_manager::get::Res) -> Result<Self> {
        let server_manager::get::Res { server } = proto;
        let server = Server::try_from_proto(server.ok_or(ConnectionError::MissingResponseField { field: "server" })?)?;
        Ok(Self::ServersGet { server })
    }
}

impl TryFromProto<server::version::Res> for Response {
    fn try_from_proto(proto: server::version::Res) -> Result<Self> {
        let server::version::Res { distribution, version } = proto;
        Ok(Self::ServerVersion { server_version: ServerVersion { distribution, version } })
    }
}

impl TryFromProto<database_manager::all::Res> for Response {
    fn try_from_proto(proto: database_manager::all::Res) -> Result<Self> {
        let database_manager::all::Res { databases } = proto;
        Ok(Self::DatabasesAll { databases: databases.into_iter().map(DatabaseInfo::try_from_proto).try_collect()? })
    }
}

impl TryFromProto<database_manager::get::Res> for Response {
    fn try_from_proto(proto: database_manager::get::Res) -> Result<Self> {
        Ok(Self::DatabaseGet {
            database: DatabaseInfo::try_from_proto(
                proto.database.ok_or(ConnectionError::MissingResponseField { field: "database" })?,
            )?,
        })
    }
}

impl FromProto<database_manager::contains::Res> for Response {
    fn from_proto(proto: database_manager::contains::Res) -> Self {
        Self::DatabasesContains { contains: proto.contains }
    }
}

impl TryFromProto<database_manager::create::Res> for Response {
    fn try_from_proto(proto: database_manager::create::Res) -> Result<Self> {
        Ok(Self::DatabaseCreate {
            database: DatabaseInfo::try_from_proto(
                proto.database.ok_or(ConnectionError::MissingResponseField { field: "database" })?,
            )?,
        })
    }
}

impl FromProto<database::delete::Res> for Response {
    fn from_proto(_proto: database::delete::Res) -> Self {
        Self::DatabaseDelete
    }
}

impl FromProto<database::schema::Res> for Response {
    fn from_proto(proto: database::schema::Res) -> Self {
        Self::DatabaseSchema { schema: proto.schema }
    }
}

impl FromProto<database::type_schema::Res> for Response {
    fn from_proto(proto: database::type_schema::Res) -> Self {
        Self::DatabaseTypeSchema { schema: proto.schema }
    }
}

impl TryFromProto<database::export::Server> for DatabaseExportResponse {
    fn try_from_proto(proto: database::export::Server) -> Result<Self> {
        use migration::export::{Done, InitialRes, ResPart, server::Server};
        match proto.server {
            Some(server) => match server.server {
                Some(Server::InitialRes(InitialRes { schema })) => Ok(Self::Schema(schema)),
                Some(Server::ResPart(ResPart { items })) => Ok(Self::Items(items)),
                Some(Server::Done(Done {})) => Ok(Self::Done),
                None => Err(ConnectionError::MissingResponseField { field: "server" }.into()),
            },
            None => Err(ConnectionError::MissingResponseField { field: "server" }.into()),
        }
    }
}

impl FromProto<typedb_protocol::Error> for ServerError {
    fn from_proto(proto: typedb_protocol::Error) -> Self {
        ServerError::new(proto.error_code, proto.domain, String::new(), proto.stack_trace)
    }
}

impl TryFromProto<transaction::Res> for TransactionResponse {
    fn try_from_proto(proto: transaction::Res) -> Result<Self> {
        match proto.res {
            Some(transaction::res::Res::OpenRes(transaction::open::Res { server_duration_millis })) => {
                Ok(Self::Open { server_duration_millis })
            }
            Some(transaction::res::Res::CommitRes(_)) => Ok(Self::Commit),
            Some(transaction::res::Res::RollbackRes(_)) => Ok(Self::Rollback),
            Some(transaction::res::Res::QueryInitialRes(initial_res)) => match initial_res.res {
                Some(res) => match res {
                    Res::Error(error) => Ok(TransactionResponse::Query(QueryResponse::from_proto(error))),
                    Res::Ok(header) => match header.ok {
                        None => Err(ConnectionError::MissingResponseField {
                            field: "transaction.res.query.initial_res.res.Ok.ok",
                        }
                        .into()),
                        Some(header) => Ok(TransactionResponse::Query(QueryResponse::try_from_proto(header)?)),
                    },
                },
                None => {
                    Err(ConnectionError::MissingResponseField { field: "transaction.res.query.initial_res.res" }.into())
                }
            },
            Some(transaction::res::Res::AnalyzeRes(analyze_resp)) => {
                Ok(TransactionResponse::Analyze(AnalyzeResponse::try_from_proto(analyze_resp)?))
            }
            None => Err(ConnectionError::MissingResponseField { field: "res" }.into()),
        }
    }
}

impl TryFromProto<typedb_protocol::query::initial_res::ok::Ok> for QueryResponse {
    fn try_from_proto(proto: typedb_protocol::query::initial_res::ok::Ok) -> Result<Self> {
        match proto {
            typedb_protocol::query::initial_res::ok::Ok::Done(done_header) => {
                Ok(QueryResponse::Ok(QueryType::try_from_proto(done_header.query_type)?))
            }
            typedb_protocol::query::initial_res::ok::Ok::ConceptDocumentStream(document_stream_header) => {
                Ok(QueryResponse::ConceptDocumentsHeader(ConceptDocumentHeader {
                    query_type: QueryType::try_from_proto(document_stream_header.query_type)?,
                }))
            }
            typedb_protocol::query::initial_res::ok::Ok::ConceptRowStream(row_stream_header) => {
                let query_structure = row_stream_header.query_structure.map(Pipeline::try_from_proto).transpose()?;
                Ok(QueryResponse::ConceptRowsHeader(ConceptRowHeader {
                    column_names: row_stream_header.column_variable_names,
                    query_type: QueryType::try_from_proto(row_stream_header.query_type)?,
                    query_structure,
                }))
            }
        }
    }
}

impl TryFromProto<typedb_protocol::query::ResPart> for TransactionResponse {
    fn try_from_proto(proto: typedb_protocol::query::ResPart) -> Result<Self> {
        match proto.res {
            Some(res) => Ok(TransactionResponse::Query(QueryResponse::try_from_proto(res)?)),
            None => Err(ConnectionError::MissingResponseField { field: "query.ResPart.res" }.into()),
        }
    }
}

impl TryFromProto<typedb_protocol::query::res_part::Res> for QueryResponse {
    fn try_from_proto(proto: typedb_protocol::query::res_part::Res) -> Result<Self> {
        match proto {
            typedb_protocol::query::res_part::Res::DocumentsRes(documents) => {
                let mut converted = Vec::with_capacity(documents.documents.len());
                for document_proto in documents.documents.into_iter() {
                    converted.push(TryFromProto::try_from_proto(document_proto)?);
                }
                Ok(QueryResponse::StreamConceptDocuments(converted))
            }
            typedb_protocol::query::res_part::Res::RowsRes(rows) => {
                let mut converted = Vec::with_capacity(rows.rows.len());
                for row_proto in rows.rows.into_iter() {
                    converted.push(TryFromProto::try_from_proto(row_proto)?);
                }
                Ok(QueryResponse::StreamConceptRows(converted))
            }
        }
    }
}

impl FromProto<typedb_protocol::Error> for QueryResponse {
    fn from_proto(proto: typedb_protocol::Error) -> Self {
        QueryResponse::Error(ServerError::from_proto(proto))
    }
}

impl FromProto<user_manager::all::Res> for Response {
    fn from_proto(proto: user_manager::all::Res) -> Self {
        Self::UsersAll { users: proto.users.into_iter().map(UserInfo::from_proto).collect() }
    }
}

impl FromProto<user_manager::get::Res> for Response {
    fn from_proto(proto: user_manager::get::Res) -> Self {
        Self::UsersGet { user: proto.user.map(UserInfo::from_proto) }
    }
}

impl FromProto<user_manager::contains::Res> for Response {
    fn from_proto(proto: user_manager::contains::Res) -> Self {
        Self::UsersContain { contains: proto.contains }
    }
}

impl FromProto<user_manager::create::Res> for Response {
    fn from_proto(_proto: user_manager::create::Res) -> Self {
        Self::UsersCreate
    }
}

impl FromProto<user::update::Res> for Response {
    fn from_proto(_proto: user::update::Res) -> Self {
        Self::UsersUpdate
    }
}

impl FromProto<user::delete::Res> for Response {
    fn from_proto(_proto: user::delete::Res) -> Self {
        Self::UsersDelete
    }
}

#[cfg(test)]
mod tests {
    use prost::{Message, bytes::Bytes};
    use typedb_protocol::{
        database_manager,
        migration::{self, Item},
    };

    use super::IntoProto;
    use crate::{connection::message::DatabaseImportRequest, database::migration::ProtoMessageIterator};

    // Real length-delimited `Item` frames from a TypeDB 3.14.1 export: a header, three each of attributes,
    // entities and relations, and the trailing checksums.
    const EXPORT_SAMPLE_HEX: &[&str] = &[
        // header
        "267a240a06332e31342e3112106c6f6164696e672d626173656c696e651a080801100118012001",
        // attribute
        "1c0a1a0a10494141414159414141414141414141411202696422021800",
        // attribute
        "1c0a1a0a10494141414159414141414141414141421202696422021801",
        // attribute
        "1c0a1a0a10494141414159414141414141414141431202696422021802",
        // entity
        "89011286010a10486741414141414141414152456f773d120c66697273742d656e746974791a1e0a1049414141415941",
        "414141414145524a57120a0a026964120418d6a4441a1f0a1049414142415941414141426f326a355a120b0a01411206",
        "18d9fce8c6061a1f0a1049414143415941414141417150356174120b0a0142120618adadfed102208ca544",
        // entity
        "89011286010a10486741414141414141414152456f303d120c66697273742d656e746974791a1e0a1049414141415941",
        "414141414145524e4f120a0a026964120418cea6441a1f0a1049414142415941414141426c446a7557120b0a01411206",
        "1896f7b8a8061a1f0a104941414341594141414141656d314263120b0a0142120618dca0edf401208da544",
        // entity
        "88011285010a10486741414141414141414152456f343d120c66697273742d656e746974791a1e0a1049414141415941",
        "414141414145524a58120a0a026964120418d7a4441a1f0a1049414142415941414141424130714171120b0a01411206",
        "18aac0ca86041a1e0a1049414143415941414141414948783930120a0a0142120518f4befc40208ea544",
        // relation
        "97011a94010a104877414141414141414141487853733d12076265747765656e22380a0e6265747765656e3a736f7572",
        "636512260a1048674141414141414141414e672b343d12120a0c66697273742d656e7469747910ee873622390a0e6265",
        "747765656e3a74617267657412270a104867414241414141414141624741513d12130a0d7365636f6e642d656e746974",
        "791084b06c28ab8a1f",
        // relation
        "98011a95010a104877414141414141414141487853773d12076265747765656e22390a0e6265747765656e3a736f7572",
        "636512270a1048674141414141414141434f5036493d12130a0c66697273742d656e7469747910a2ffb80422390a0e62",
        "65747765656e3a74617267657412270a104867414241414141414141535141493d12130a0d7365636f6e642d656e7469",
        "74791082804928ac8a1f",
        // relation
        "98011a95010a104877414141414141414141487853303d12076265747765656e22380a0e6265747765656e3a736f7572",
        "636512260a1048674141414141414141415955714d3d12120a0c66697273742d656e7469747910a3a561223a0a0e6265",
        "747765656e3a74617267657412280a104867414241414141414141396463733d12140a0d7365636f6e642d656e746974",
        "7910cbebf50128ad8a1f",
        // checksums
        "1c82011908808ece1c10c192a147188087a70e20808ece1c2880aaea55",
    ];

    fn export_sample() -> Vec<u8> {
        let hex = EXPORT_SAMPLE_HEX.concat();
        (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
    }

    fn generated_import_client(client: migration::import::client::Client) -> Vec<u8> {
        database_manager::import::Client { client: Some(migration::import::Client { client: Some(client) }) }
            .encode_to_vec()
    }

    // Encodes the request for `items` both as the driver sends them, still encoded, and through the generated
    // messages after decoding them.
    fn assert_encoded_items_match_generated(items: Vec<Bytes>) {
        let decoded = items.iter().map(|item| Item::decode(item.clone()).unwrap()).collect();
        let expected =
            generated_import_client(migration::import::client::Client::ReqPart(migration::import::client::ReqPart {
                items: decoded,
            }));
        assert_eq!(DatabaseImportRequest::ItemPart { items }.into_proto().encode_to_vec(), expected);
    }

    #[test]
    fn encoded_items_are_sent_as_the_generated_messages_would_send_them() {
        let sample = export_sample();
        let mut iterator = ProtoMessageIterator::<Item, _>::new(sample.as_slice(), "sample");
        let items: Vec<Bytes> = std::iter::from_fn(|| iterator.next_encoded()).map(Result::unwrap).collect();
        assert_eq!(items.len(), 11);
        for batch_size in [1, 4, 250] {
            for batch in items.chunks(batch_size) {
                assert_encoded_items_match_generated(batch.to_vec());
            }
        }
    }

    #[test]
    fn other_import_requests_are_sent_as_the_generated_messages_would_send_them() {
        let (name, schema) = ("db".to_owned(), "define entity person;".to_owned());
        assert_eq!(
            DatabaseImportRequest::Initial { name: name.clone(), schema: schema.clone() }.into_proto().encode_to_vec(),
            generated_import_client(migration::import::client::Client::InitialReq(
                migration::import::client::InitialReq { name, schema }
            ))
        );
        assert_eq!(
            DatabaseImportRequest::Done.into_proto().encode_to_vec(),
            generated_import_client(migration::import::client::Client::Done(migration::import::client::Done {}))
        );
    }

    // Compares the requests for a whole export file, e.g.
    // `--test_env=TYPEDB_DRIVER_IMPORT_SAMPLE_FILE=/path/to/data.typedb --spawn_strategy=local`
    #[test]
    fn encoded_items_match_generated_messages_for_sample_file() {
        let Ok(path) = std::env::var("TYPEDB_DRIVER_IMPORT_SAMPLE_FILE") else {
            return;
        };
        let reader = crate::database::migration::try_open_import_file(&path).unwrap();
        let mut iterator = ProtoMessageIterator::<Item, _>::new(reader, &path);
        let items: Vec<Bytes> = std::iter::from_fn(|| iterator.next_encoded()).map(Result::unwrap).collect();
        for batch in items.chunks(250) {
            assert_encoded_items_match_generated(batch.to_vec());
        }
        println!("{} items identical in {path}", items.len());
    }
}
