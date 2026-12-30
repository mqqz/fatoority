package com.fatoora

/** A read-only list of the items for which [include] is true, or of all of them. */
internal inline fun <T> plainList(length: ULong, include: (ULong) -> Boolean = { true }, item: (ULong) -> T): List<T> =
    java.util.Collections.unmodifiableList((0UL until length).filter(include).map(item))
