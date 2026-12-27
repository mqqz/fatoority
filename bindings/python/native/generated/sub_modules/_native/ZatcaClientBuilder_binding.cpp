#include "diplomat_nanobind_common.hpp"


#include "Config.hpp"
#include "ZatcaClientBuilder.hpp"

namespace _native {
void add_ZatcaClientBuilder_binding(nb::module_ mod) {
    PyType_Slot _native_ZatcaClientBuilder_slots[] = {
        {Py_tp_free, (void *)_native::ZatcaClientBuilder::operator delete },
        {Py_tp_dealloc, (void *)diplomat_tp_dealloc},
        {0, nullptr}};
    
    nb::class_<_native::ZatcaClientBuilder> opaque(mod, "ZatcaClientBuilder", nb::type_slots(_native_ZatcaClientBuilder_slots), "Settings for a client. Everything you do not set keeps its default: 60\nseconds for a request, 10 seconds to connect, 16 MiB for a response, the\naddress of the environment, and the proxy settings of the system.");
    opaque
        .def("build", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::build)), "Create the client. Invalid settings are reported here. The builder can be\nused again.")
        .def("disable_proxy", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::disable_proxy)), "Connect directly, and ignore the proxy settings of the system.")
        .def("disable_sandbox_clearance", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::disable_sandbox_clearance)), "Make the sandbox answer every clearance as if ZATCA had disabled clearance, to try\nwhat your application does then. It changes nothing at ZATCA. For simulation and\nproduction it is an invalid setting.")
        .def_static("new", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::new_)), "config"_a)
        .def("set_connect_timeout", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::set_connect_timeout)), "timeout_ms"_a, "Limit making a connection, with the DNS lookup and the TLS handshake, in\nmilliseconds. It counts towards the timeout of the request.")
        .def("set_endpoint", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::set_endpoint)), "url"_a, "Send the requests, with the credentials and invoices in them, to another\naddress: a test server, or a gateway that you are allowed to use. A\nproduction client only takes an https address, or http to this machine.")
        .def("set_max_response_bytes", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::set_max_response_bytes)), "bytes"_a, "Limit the size of a response, in bytes. Reading stops at the limit, and the\nrequest fails with a network error.")
        .def("set_proxy", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::set_proxy)), "url"_a, "Send every request through this HTTP proxy, whatever the proxy settings of\nthe system are. The URL can have a user name and password. A production\nclient does not take a proxy together with an http endpoint.")
        .def("set_timeout", std::move(maybe_op_unwrap(&_native::ZatcaClientBuilder::set_timeout)), "timeout_ms"_a, "Limit each whole request, from connecting until the response is read, in\nmilliseconds. After a timeout ZATCA may still have processed the request.");
}

} 